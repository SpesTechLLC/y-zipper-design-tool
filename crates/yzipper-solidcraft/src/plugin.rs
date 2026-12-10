mod fittings;
mod straight;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use yzipper_core::fittings::FittingKind;
use yzipper_core::{
    Coupon, Design, Invalid, Mode, Path, Plan, Plane, ROW_GAP, VERSION, coupon_designs,
};

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
use craft::plugin::types::{FieldFailure, PluginError};
use craft::plugin::{commands, control, design_state};
use exports::craft::plugin::entry::Guest;

const MAX_MODELS: usize = 32;
const PRESETS: &str = include_str!("../../../schemas/presets.json");

struct Plugin;

#[derive(Default, Deserialize, Serialize)]
struct Registry {
    next: u32,
    models: BTreeMap<String, Model>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    fittings: BTreeMap<String, fittings::Fitting>,
    #[serde(default)]
    next_fitting: u32,
}

#[derive(Deserialize, Serialize)]
struct Model {
    id: String,
    plugin_version: String,
    design: Design,
    coupon: Option<Coupon>,
    strips: Vec<Strip>,
}

#[derive(Deserialize, Serialize)]
struct Strip {
    body: String,
    variant: u32,
    plate: u32,
    strip: u32,
    clearance_mm: f64,
    bridge_thickness_mm: f64,
    feature_ids: Vec<u64>,
}

#[derive(Deserialize)]
struct ModelId {
    model_id: String,
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = decode("params", &params)?;
        let response = match entry.as_str() {
            "describe" => json!({
                "version": VERSION,
                "units": {"length": "mm", "angle": "deg"},
                "geometry": "Experimental three-sided alternating-lobe tooth",
                "paths": ["straight", "arc"],
                "modes": ["zipped", "flat"],
                "entries": ["describe", "validate", "generate", "inspect", "regenerate",
                    "list-presets", "generate-test-piece", "list-models", "remove", "validate-fitting", "generate-slider", "generate-joint"],
                "limits": {"teeth_per_strip": yzipper_core::MAX_TEETH, "models_per_design": MAX_MODELS},
                "defaults": Design::default(),
                "fit_verification": "CAD only. Print a short fit coupon before fabricating longer strips."
            }),
            "list-presets" => decode("presets", PRESETS)?,
            "validate-straight" => straight::validate(params)?,
            "generate-straight" => straight::rails(params)?,
            "generate-locking-slider" => straight::slider(params)?,
            "validate" => {
                let design = parse_design(params)?;
                json!({"valid": true, "design": design, "plan": validate(&design)?})
            }
            "generate" => generate(parse_design(params)?, None)?,
            "validate-fitting" => fittings::execute(None, params)?,
            "generate-slider" => fittings::execute(Some(FittingKind::Slider), params)?,
            "generate-joint" => fittings::execute(Some(FittingKind::Joint), params)?,
            "generate-test-piece" => {
                let kind = if params["kind"].is_null() {
                    Coupon::Fit
                } else {
                    from_value("kind", params["kind"].clone())?
                };
                generate(coupon_designs(kind)[0].clone(), Some(kind))?
            }
            "list-models" => {
                let storage = read_registry()?;
                json!({"models": storage.models.values().collect::<Vec<_>>(), "fittings": storage.fittings.values().collect::<Vec<_>>()})
            }
            "inspect" => {
                let input: ModelId = from_value("model_id", params)?;
                let storage = read_registry()?;
                if let Some(fitting) = storage.fittings.get(&input.model_id) {
                    json!({
                        "fitting": fitting,
                        "measurement": fittings::measure(&fitting.body)?,
                        "design_token": decode::<Value>("design_token", &design_state::get_token()?)?
                    })
                } else {
                    inspect(model(&storage, &input.model_id)?)?
                }
            }
            "regenerate" => regenerate(params)?,
            "remove" => {
                let input: ModelId = from_value("model_id", params)?;
                let mut storage = read_registry()?;
                if let Some(fitting) = storage.fittings.get(&input.model_id) {
                    remove_owned([(fitting.body.as_str(), fitting.feature_ids.as_slice())])?;
                    storage.fittings.remove(&input.model_id);
                } else {
                    remove_geometry(model(&storage, &input.model_id)?)?;
                    storage.models.remove(&input.model_id);
                }
                save_registry(&storage)?;
                json!({"removed": input.model_id})
            }
            _ => {
                return Err(invalid(
                    "entry",
                    "Discover Y-Zipper entries through plugin.tools.",
                ));
            }
        };
        Ok(response.to_string())
    }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: format!("{field}: {}", reason.to_string()),
    })
}

fn validate(design: &Design) -> Result<Plan, PluginError> {
    design
        .validate()
        .map_err(|Invalid { field, reason }| invalid(field, reason))
}

fn decode<T: DeserializeOwned>(field: &str, text: &str) -> Result<T, PluginError> {
    serde_json::from_str(text).map_err(|e| invalid(field, e))
}

fn from_value<T: DeserializeOwned>(field: &str, value: Value) -> Result<T, PluginError> {
    serde_json::from_value(value).map_err(|e| invalid(field, e))
}

fn parse_design(value: Value) -> Result<Design, PluginError> {
    from_value("design", value)
}

fn host(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    let value: Value = decode("host_response", &reply)?;
    if let Some(error) = value.get("error").filter(|error| !error.is_null()) {
        return Err(invalid("geometry", format!("{command}: {error}")));
    }
    Ok(value)
}

fn read_registry() -> Result<Registry, PluginError> {
    let info = host("storage.get", json!({}))?;
    if info["document"].is_null() {
        return Ok(Registry::default());
    }
    if !matches!(info["format"].as_u64(), Some(1 | 2)) {
        return Err(invalid(
            "storage",
            "Open this design with the Y-Zipper version that wrote its data.",
        ));
    }
    from_value("storage", info["document"].clone())
}

fn save_registry(registry: &Registry) -> Result<(), PluginError> {
    host("storage.set", json!({"document": registry}))?;
    Ok(())
}

fn model<'a>(storage: &'a Registry, id: &str) -> Result<&'a Model, PluginError> {
    storage
        .models
        .get(id)
        .ok_or_else(|| invalid("model_id", "Use list-models to find an ID in this design."))
}

fn generate(design: Design, coupon: Option<Coupon>) -> Result<Value, PluginError> {
    validate(&design)?;
    let mut storage = read_registry()?;
    if storage.models.len() >= MAX_MODELS {
        return Err(invalid(
            "model_id",
            "Use a new design or remove a stored Y-Zipper before adding another.",
        ));
    }
    storage.next = storage
        .next
        .checked_add(1)
        .ok_or_else(|| invalid("storage", "Open a new design."))?;
    let id = format!("YZ-{:03}", storage.next);
    let (model, reply) = build_model(&id, design, coupon)?;
    storage.models.insert(id, model);
    save_registry(&storage)?;
    Ok(reply)
}

fn regenerate(input: Value) -> Result<Value, PluginError> {
    let p: ModelId = from_value("model_id", input.clone())?;
    let mut storage = read_registry()?;
    if storage.fittings.contains_key(&p.model_id) {
        return Err(invalid(
            "model_id",
            "Use generate-slider or generate-joint to create a fitting with different parameters.",
        ));
    }
    let old = model(&storage, &p.model_id)?;
    if old.coupon.is_some() {
        return Err(invalid(
            "model_id",
            "For a coupon set, generate a new coupon set or remove the old one.",
        ));
    }
    let input = input
        .as_object()
        .ok_or_else(|| invalid("params", "Supply a JSON object."))?;
    if input.len() == 1 {
        return Err(invalid(
            "params",
            "Provide at least one changed design field.",
        ));
    }
    let mut merged = json!(old.design);
    for (key, value) in input {
        if key != "model_id" {
            merged[key] = value.clone();
        }
    }
    let design = parse_design(merged)?;
    validate(&design)?;
    remove_geometry(old)?;
    let (replacement, reply) = build_model(&p.model_id, design, None)?;
    storage.models.insert(p.model_id, replacement);
    save_registry(&storage)?;
    Ok(reply)
}

fn remove_geometry(model: &Model) -> Result<(), PluginError> {
    remove_owned(
        model
            .strips
            .iter()
            .map(|s| (s.body.as_str(), s.feature_ids.as_slice())),
    )
}
fn remove_owned<'a>(
    bodies: impl IntoIterator<Item = (&'a str, &'a [u64])>,
) -> Result<(), PluginError> {
    let mut owned = BTreeSet::new();
    for (body, feature_ids) in bodies {
        let result = host("model.body_features", json!({"body": body}))?;
        let Some(features) = result["bodies"][0]["features"].as_array() else {
            return Err(invalid(
                "model_id",
                format!("Body '{}' is missing or renamed.", body),
            ));
        };
        if features.is_empty()
            || !features.iter().all(|feature| {
                feature["id"]
                    .as_u64()
                    .is_some_and(|id| feature_ids.contains(&id))
            })
        {
            return Err(invalid(
                "model_id",
                format!(
                    "Body '{}' was edited outside Y-Zipper. Undo those edits or generate a new model.",
                    body
                ),
            ));
        }
        owned.extend(feature_ids.iter().copied());
    }
    let reply = host("timeline.delete", json!({"features": owned}))?;
    let deleted: BTreeSet<u64> = from_value("deleted", reply["deleted"].clone())?;
    if deleted != owned
        || reply["failing"]
            .as_array()
            .is_some_and(|features| !features.is_empty())
    {
        return Err(invalid(
            "model_id",
            "Other features depend on this Y-Zipper. Remove those dependencies or generate a separate model.",
        ));
    }
    Ok(())
}

fn inspect(model: &Model) -> Result<Value, PluginError> {
    let bodies: Vec<_> = model.strips.iter().map(|s| &s.body).collect();
    let measurements = host("inspect.measure", json!({"bodies": bodies}))?;
    Ok(
        json!({"model": model, "measurement": measurements, "design_token": decode::<Value>("design_token", &design_state::get_token()?)?}),
    )
}

fn build_model(
    id: &str,
    design: Design,
    coupon: Option<Coupon>,
) -> Result<(Model, Value), PluginError> {
    let designs = coupon.map_or_else(|| vec![design.clone()], coupon_designs);
    let plans: Vec<Plan> = designs.iter().map(validate).collect::<Result<_, _>>()?;
    let expected: u32 = plans.iter().map(|p| p.expected_bodies).sum();
    let mut strips = Vec::with_capacity(expected as usize);
    for (variant, (design, plan)) in designs.iter().zip(&plans).enumerate() {
        let layout_y = variant as f64 * (3.0 * (design.width_mm + ROW_GAP) + ROW_GAP);
        for (plate, tile) in plan.tiles.iter().copied().enumerate() {
            for strip in 0..3 {
                if control::cancelled() {
                    return Err(PluginError::Cancelled);
                }
                let plane = design.plane(strip, plate as u32, layout_y);
                let body = format!(
                    "{id} V{} P{} {}",
                    variant + 1,
                    plate + 1,
                    ["A", "B", "C"][strip as usize]
                );
                let feature_ids = if design.path == Path::Arc {
                    build_arc_strip(design, plan, strip, &body)?
                } else {
                    let bridge_sketch = profile(
                        &plane,
                        &format!("{body} bridge profile"),
                        plan.bridge(tile),
                        None,
                    )?;
                    let bridge_feature = extrude(
                        &plane,
                        bridge_sketch,
                        design.bridge_thickness_mm,
                        &body,
                        false,
                    )?;
                    let tooth = plan.teeth(tile).next().ok_or_else(|| {
                        invalid("tooth_count", "Use at least one tooth per plate.")
                    })?;
                    let teeth_sketch = profile(
                        &plane,
                        &format!("{body} tooth profiles"),
                        tooth,
                        Some((tile.tooth_count, plan.actual_pitch_mm)),
                    )?;
                    let teeth_feature =
                        extrude(&plane, teeth_sketch, design.tooth_depth_mm, &body, true)?;
                    vec![bridge_sketch, bridge_feature, teeth_sketch, teeth_feature]
                };
                strips.push(Strip {
                    body,
                    variant: variant as u32 + 1,
                    plate: plate as u32 + 1,
                    strip: strip + 1,
                    clearance_mm: design.clearance_mm,
                    bridge_thickness_mm: design.bridge_thickness_mm,
                    feature_ids,
                });
            }
        }
    }
    let model = Model {
        id: id.into(),
        design,
        coupon,
        strips,
        plugin_version: VERSION.into(),
    };
    let report = inspect(&model)?;
    let measures = &report["measurement"];
    if measures["body_count"].as_u64() != Some(u64::from(expected))
        || measures["bodies"].as_array().is_none_or(|bodies| {
            bodies.iter().any(|body| {
                body["closed"] != true || body["volume_mm3"].as_f64().is_none_or(|v| v <= 0.0)
            })
        })
    {
        return Err(invalid(
            "geometry",
            "The kernel did not create the expected number of closed strips. Reduce tooth depth or tooth count.",
        ));
    }
    let bodies: Vec<_> = model.strips.iter().map(|s| &s.body).collect();
    let collision = if model.design.mode == Mode::Zipped {
        let r = host("inspect.interference", json!({"bodies": bodies}))?;
        if r["count"].as_u64() != Some(0)
            || r["pairs_not_checked"].as_u64().unwrap_or(0) != 0
            || r["unchecked"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
        {
            return Err(invalid(
                "geometry",
                "The interference check found a collision or an incomplete check. Increase clearance or simplify the design.",
            ));
        }
        json!({"count": 0})
    } else {
        Value::Null
    };
    let response =
        json!({"model": model, "plans": plans, "measurement": measures, "interference": collision});
    Ok((model, response))
}

fn build_arc_strip(
    design: &Design,
    plan: &Plan,
    strip: u32,
    body: &str,
) -> Result<Vec<u64>, PluginError> {
    let (origin, dir) = design.arc_axis();
    let axis = json!({"origin": origin.map(mm), "dir": dir});
    let degrees = |length: f64| (length / design.arc_radius_mm).to_degrees();
    let start = design.arc_plane(strip, 0.0);
    let bridge_sketch = profile(
        &start,
        &format!("{body} bridge section"),
        plan.arc_bridge_section(design.bridge_thickness_mm),
        None,
    )?;
    let bridge_feature = revolve(
        bridge_sketch,
        &axis,
        degrees(plan.centreline_length_mm),
        body,
        &format!("{body} bridge arc"),
        false,
    )?;
    let mut ids = vec![bridge_sketch, bridge_feature];

    let seed = format!("{body} tooth seed");
    for (i, (a, b, section)) in plan
        .arc_tooth_sections(design.tooth_depth_mm)
        .into_iter()
        .enumerate()
    {
        let name = format!("{seed} {}", i + 1);
        let profile_id = profile(
            &design.arc_plane(strip, a),
            &format!("{name} profile"),
            section,
            None,
        )?;
        ids.push(profile_id);
        ids.push(revolve(
            profile_id,
            &axis,
            degrees(b - a),
            &seed,
            &name,
            i > 0,
        )?);
    }
    let pattern = host(
        "solid.pattern.circular",
        json!({
            "bodies": [seed],
            "axis": axis,
            "count": plan.tooth_count,
            "angle": degrees(plan.actual_pitch_mm * f64::from(plan.tooth_count - 1)),
            "body_name_template": format!("{body} tooth {{i}}"),
            "name": format!("{body} tooth pattern")
        }),
    )?;
    ids.push(required_id(&pattern, "feature")?);
    let mut tools = vec![seed];
    tools.extend((1..plan.tooth_count).map(|i| format!("{body} tooth {i}")));
    let joined = host(
        "solid.combine",
        json!({
            "target": body, "tools": tools, "operation": "join", "name": format!("{body} tooth union")
        }),
    )?;
    if joined["changed_bodies"]
        .as_array()
        .is_none_or(|names| !names.iter().any(|name| name == body))
        || joined["created_bodies"]
            .as_array()
            .is_some_and(|names| !names.is_empty())
    {
        return Err(invalid(
            "geometry",
            "The arc teeth did not join the bridge into one closed strip.",
        ));
    }
    ids.push(required_id(&joined, "feature")?);
    Ok(ids)
}

fn revolve(
    sketch: u64,
    axis: &Value,
    angle: f64,
    body: &str,
    name: &str,
    join: bool,
) -> Result<u64, PluginError> {
    let mut args = json!({
        "sketch": sketch, "axis": axis, "angle": angle, "name": name,
        "operation": if join { "join" } else { "new" }
    });
    if join {
        args["targets"] = json!([body]);
    } else {
        args["body_name"] = json!(body);
    }
    let reply = host("solid.revolve", args)?;
    let names = if join {
        &reply["changed_bodies"]
    } else {
        &reply["created_bodies"]
    };
    if names
        .as_array()
        .is_none_or(|names| !names.iter().any(|name| name == body))
        || (join
            && reply["created_bodies"]
                .as_array()
                .is_some_and(|names| !names.is_empty()))
    {
        return Err(invalid(
            "geometry",
            format!("Revolve did not create the expected arc solid '{body}'."),
        ));
    }
    required_id(&reply, "feature")
}

fn profile(
    plane: &Plane,
    name: &str,
    points: impl AsRef<[[f64; 2]]>,
    pattern: Option<(u32, f64)>,
) -> Result<u64, PluginError> {
    let created = host(
        "sketch.create",
        json!({
            "name": name,
            "plane": {"origin": plane.origin.map(mm), "x_dir": plane.along, "y_dir": plane.across}
        }),
    )?;
    let id = required_id(&created, "sketch")?;
    let drawn = host(
        "sketch.line",
        json!({
            "points": points.as_ref(), "closed": true, "infer": false
        }),
    )?;
    let fixed = host(
        "sketch.constraint.fix",
        json!({
            "entities": drawn["created"]["points"], "fixed": true
        }),
    )?;
    let state = if let Some((count, spacing)) = pattern.filter(|(count, _)| *count > 1) {
        host(
            "sketch.pattern.rectangular",
            json!({
                "entities": drawn["created"]["curves"], "dir": [1, 0], "count": count, "spacing": mm(spacing)
            }),
        )?
    } else {
        fixed
    };
    if state["sketch"]["dof"].as_u64() != Some(0) {
        return Err(invalid(
            "geometry",
            "A generated sketch was not fully constrained.",
        ));
    }
    host("sketch.finish", json!({}))?;
    Ok(id)
}
fn extrude(
    plane: &Plane,
    sketch: u64,
    depth: f64,
    body: &str,
    join: bool,
) -> Result<u64, PluginError> {
    let mut args = json!({
        "sketch": sketch,
        "name": format!("{body} {}", if join { "teeth" } else { "bridge" }),
        "distance": mm(depth),
        "direction": if plane.depth_sign < 0.0 { "negative" } else { "positive" },
        "operation": if join { "join" } else { "new" }
    });
    if join {
        args["targets"] = json!([body]);
    } else {
        args["body_name"] = json!(body);
    }
    let reply = host("solid.extrude", args)?;
    let names = if join {
        &reply["changed_bodies"]
    } else {
        &reply["created_bodies"]
    };
    if names
        .as_array()
        .is_none_or(|names| !names.iter().any(|name| name == body))
        || (join
            && reply["created_bodies"]
                .as_array()
                .is_some_and(|new| !new.is_empty()))
    {
        return Err(invalid(
            "geometry",
            format!("The operation did not create or join exactly the expected body '{body}'."),
        ));
    }
    required_id(&reply, "feature")
}

fn required_id(reply: &Value, key: &str) -> Result<u64, PluginError> {
    reply[key]
        .as_u64()
        .ok_or_else(|| invalid("host_response", format!("SolidCraft did not return {key}.")))
}

fn mm(value: f64) -> String {
    format!("{value:.9} mm")
}

export!(Plugin);
