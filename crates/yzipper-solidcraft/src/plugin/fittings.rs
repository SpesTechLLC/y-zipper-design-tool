use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use yzipper_core::fittings::{FittingKind, JointPlan, SectionSize, SliderPlan, triangle};

use super::PluginError;
use super::{
    MAX_MODELS, Path, Plane, Registry, VERSION, from_value, host, invalid, mm, model, profile,
    read_registry, required_id, save_registry,
};

#[derive(Deserialize, Serialize)]
pub(super) struct Fitting {
    pub id: String,
    pub body: String,
    pub feature_ids: Vec<u64>,
    pub source_model_id: Option<String>,
    pub plan: Value,
    pub print_origin_mm: [f64; 2],
    pub plugin_version: String,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Plan {
    Slider(SliderPlan),
    Joint(JointPlan),
}

impl Plan {
    fn title(&self) -> &'static str {
        match self {
            Self::Slider(_) => "Slider",
            Self::Joint(_) => "Joint",
        }
    }

    fn description(&self) -> Value {
        let mut value = json!(self);
        if let Self::Slider(plan) = self {
            let length = plan.settings.guide_length_mm;
            let envelopes: Vec<_> = (0..3)
                .map(|i| [plan.strip_envelope(i, 0.0), plan.strip_envelope(i, length)])
                .collect();
            value["strip_envelopes_xy_mm"] = json!(envelopes);
        }
        value
    }

    fn width(&self) -> f64 {
        match self {
            Self::Slider(p) => p.outside_xy_mm[0],
            Self::Joint(p) => p.shoulder_width_mm,
        }
    }
}

pub(super) fn execute(kind: Option<FittingKind>, params: Value) -> Result<Value, PluginError> {
    let generate = kind.is_some();
    let mut input = from_value::<serde_json::Map<String, Value>>("params", params)?;
    let kind = match kind {
        Some(kind) => kind,
        None => from_value(
            "kind",
            input
                .remove("kind")
                .ok_or_else(|| invalid("kind", "Select slider or joint."))?,
        )?,
    };
    let model_id = input
        .remove("model_id")
        .map(|v| from_value::<Option<String>>("model_id", v))
        .transpose()?
        .flatten()
        .filter(|id| !id.trim().is_empty());
    let width = input
        .remove("width_mm")
        .map(|v| from_value("width_mm", v))
        .transpose()?;
    let depth = input
        .remove("tooth_depth_mm")
        .map(|v| from_value("tooth_depth_mm", v))
        .transpose()?;
    let mut registry = if generate || model_id.is_some() {
        read_registry()?
    } else {
        Registry::default()
    };
    let section = if let Some(id) = &model_id {
        if width.is_some() || depth.is_some() {
            return Err(invalid(
                "model_id",
                "Leave section dimensions blank when using a saved model.",
            ));
        }
        let reference = model(&registry, id)?;
        if reference.design.path != Path::Straight {
            return Err(invalid(
                "model_id",
                "Choose a straight Y-Zipper. This fitting has a straight guide and insertion axis.",
            ));
        }
        SectionSize::from(&reference.design)
    } else {
        let default = SectionSize::from(&yzipper_core::Design::default());
        SectionSize {
            width_mm: width.unwrap_or(default.width_mm),
            tooth_depth_mm: depth.unwrap_or(default.tooth_depth_mm),
        }
    };
    let settings = Value::Object(input);
    let plan = match kind {
        FittingKind::Slider => {
            SliderPlan::new(section, from_value("settings", settings)?).map(Plan::Slider)
        }
        FittingKind::Joint => {
            JointPlan::new(section, from_value("settings", settings)?).map(Plan::Joint)
        }
    }
    .map_err(|err| invalid(err.field, err.reason))?;
    let note = match kind {
        FittingKind::Slider => {
            "Feed three clean strip ends through the wide inlet. This tapered guide has not been physically cycled."
        }
        FittingKind::Joint => {
            "Straight slip-fit spigots align two rods. The joint has no axial lock and has not been physically load tested."
        }
    };
    if !generate {
        return Ok(
            json!({"valid": true, "source_model_id": model_id, "plan": plan.description(), "note": note}),
        );
    }

    if registry.fittings.len() >= MAX_MODELS {
        return Err(invalid(
            "storage",
            "Remove an older fitting or use a new design.",
        ));
    }
    registry.next_fitting = registry
        .next_fitting
        .checked_add(1)
        .ok_or_else(|| invalid("storage", "Open a new design."))?;
    let id = format!("YZ-F{:03}", registry.next_fitting);
    let body = format!("{id} {}", plan.title());
    let origin = auto_place(&plan)?;
    let feature_ids = match &plan {
        Plan::Slider(p) => build_slider(p, origin, &body)?,
        Plan::Joint(p) => build_joint(p, origin, &body)?,
    };
    let measurement = measure(&body)?;
    if measurement["body_count"] != 1
        || measurement["bodies"][0]["closed"] != true
        || measurement["total"]["volume_mm3"]
            .as_f64()
            .is_none_or(|v| v <= 0.0)
    {
        return Err(invalid(
            "geometry",
            "The fitting did not combine into a single closed solid.",
        ));
    }
    let fitting = Fitting {
        id: id.clone(),
        body,
        feature_ids,
        source_model_id: model_id,
        plan: plan.description(),
        print_origin_mm: origin,
        plugin_version: VERSION.into(),
    };
    let reply = json!({"fitting": fitting, "measurement": measurement, "note": note});
    registry.fittings.insert(id, fitting);
    save_registry(&registry)?;
    Ok(reply)
}

pub(super) fn measure(body: &str) -> Result<Value, PluginError> {
    host("inspect.measure", json!({"bodies": [body]}))
}

fn auto_place(plan: &Plan) -> Result<[f64; 2], PluginError> {
    let measured = host("inspect.measure", json!({}))?;
    let farthest_x = measured["bodies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|body| body["bbox"]["max"][0].as_f64())
        .fold(0.0_f64, f64::max);
    Ok([
        farthest_x + 4.0 + plan.width() / 2.0,
        4.0 + plan.width() / 3.0_f64.sqrt(),
    ])
}

fn print_plane(origin: [f64; 2], z: f64) -> Plane {
    Plane {
        origin: [origin[0], origin[1], z],
        along: [1.0, 0.0, 0.0],
        across: [0.0, 1.0, 0.0],
        depth_sign: 1.0,
    }
}

fn loft(body: &str, name: &str, sketches: [u64; 2], op: &str) -> Result<u64, PluginError> {
    let mut args = json!({
        "sections": sketches.map(|sketch| json!({"sketch": sketch})),
        "name": name, "operation": op,
    });
    if op == "new" {
        args["body_name"] = json!(body);
    } else {
        args["targets"] = json!([body]);
    }
    feature_on_body(host("solid.loft", args)?, body, op != "new")
}

fn feature_on_body(reply: Value, body: &str, edit: bool) -> Result<u64, PluginError> {
    let names = if edit {
        &reply["changed_bodies"]
    } else {
        &reply["created_bodies"]
    };
    if names
        .as_array()
        .is_none_or(|names| names.len() != 1 || names[0] != body)
        || (edit
            && reply["created_bodies"]
                .as_array()
                .is_some_and(|names| !names.is_empty()))
    {
        return Err(invalid(
            "geometry",
            format!("A fitting feature did not produce the expected body '{body}'."),
        ));
    }
    required_id(&reply, "feature")
}

fn ruled_pair<const N: usize>(
    body: &str,
    feature_name: &str,
    op: &str,
    origin: [f64; 2],
    ends: [(f64, [[f64; 2]; N]); 2],
    owned: &mut Vec<u64>,
) -> Result<(), PluginError> {
    let mut sketches = [0; 2];
    for (index, (z, points)) in ends.into_iter().enumerate() {
        let name = format!("{feature_name} profile {}", index + 1);
        sketches[index] = profile(&print_plane(origin, z), &name, points, None)?;
    }
    owned.extend(sketches);
    owned.push(loft(body, feature_name, sketches, op)?);
    Ok(())
}

fn build_slider(plan: &SliderPlan, origin: [f64; 2], body: &str) -> Result<Vec<u64>, PluginError> {
    let length = plan.settings.guide_length_mm;
    let mut owned = Vec::new();
    ruled_pair(
        body,
        &format!("{body} ring"),
        "new",
        origin,
        [(0.0, plan.outside(0.0)), (length, plan.outside(length))],
        &mut owned,
    )?;
    // Let the cavity cutter project past the ends so both mouths stay open.
    let a = -0.2;
    let b = length + 0.2;
    ruled_pair(
        body,
        &format!("{body} passage"),
        "cut",
        origin,
        [(a, plan.passage(a)), (b, plan.passage(b))],
        &mut owned,
    )?;

    let mut tools = Vec::with_capacity(4);
    for i in 0..3 {
        let name = format!("{body} rib {}", i + 1);
        let sketch = profile(
            &print_plane(origin, 0.0),
            &format!("{name} profile"),
            plan.rib(i),
            None,
        )?;
        owned.push(sketch);
        let reply = host(
            "solid.extrude",
            json!({
                "sketch": sketch, "distance": mm(plan.rib_height_mm), "operation": "new",
                "name": name, "body_name": name,
            }),
        )?;
        owned.push(feature_on_body(reply, &name, false)?);
        tools.push(name);
    }
    let core = format!("{body} inner guide");
    ruled_pair(
        &core,
        &core,
        "new",
        origin,
        [(0.0, plan.core(0.0)), (length, plan.core(length))],
        &mut owned,
    )?;
    tools.push(core);
    let reply = host(
        "solid.combine",
        json!({
            "target": body, "tools": tools, "operation": "join", "name": format!("{body} unite guides"),
        }),
    )?;
    owned.push(feature_on_body(reply, body, true)?);
    Ok(owned)
}

fn build_joint(plan: &JointPlan, origin: [f64; 2], body: &str) -> Result<Vec<u64>, PluginError> {
    let mut owned = Vec::new();
    let mut previous = None;
    for (index, [z, radius]) in plan.profiles_mm.into_iter().enumerate() {
        let name = format!("{body} section {}", index + 1);
        let section = profile(&print_plane(origin, z), &name, triangle(radius), None)?;
        owned.push(section);
        if let Some(last) = previous {
            let operation = if index == 1 { "new" } else { "join" };
            owned.push(loft(
                body,
                &format!("{body} span {index}"),
                [last, section],
                operation,
            )?);
        }
        previous = Some(section);
    }
    Ok(owned)
}
