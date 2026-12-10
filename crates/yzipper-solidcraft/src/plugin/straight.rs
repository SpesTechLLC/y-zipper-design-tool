use serde::Deserialize;
use serde_json::{Value, json};
use yzipper_core::{Invalid, Plane, straight::*};

use super::{PluginError, from_value, host, invalid, profile, required_id};

#[derive(Default, Deserialize)]
#[serde(default)]
struct RailInput {
    #[serde(flatten)]
    rail: RailSettings,
    layout: Layout,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Layout {
    #[default]
    Flat,
    Closed,
}

pub(super) fn validate(params: Value) -> Result<Value, PluginError> {
    let input: RailInput = from_value("params", params)?;
    let rail = input.rail.validate().map_err(geometry_input)?;
    Ok(json!({
        "valid": true,
        "length_mm": rail.length(),
        "pitch_mm": PITCH,
        "width_mm": 2.0 * HALF_WIDTH,
        "tooth_height_mm": WALL,
        "teeth_per_rail": rail.teeth_per_rail,
        "bridge_thickness_mm": rail.bridge_thickness_mm,
        "print_chamfer_mm": rail.print_chamfer_mm,
        "ball_diameter_mm": 2.0 * BALL_RADIUS,
        "socket_diameter_mm": 2.0 * SOCKET_RADIUS
    }))
}

fn geometry_input(error: Invalid) -> PluginError {
    invalid(error.field, error.reason)
}

pub(super) fn rails(params: Value) -> Result<Value, PluginError> {
    let input: RailInput = from_value("params", params)?;
    let rail = input.rail.validate().map_err(geometry_input)?;
    let (label, x) = next_location("Y-Zipper rails")?;
    let [first, last] = rail.bridge_ends();
    let body = format!("{label} 1");
    let tooth = format!("{label} seed");
    let y = match input.layout {
        Layout::Flat => HALF_WIDTH + 5.0,
        Layout::Closed => 0.0,
    };

    tooth_blank(&tooth, [x, y, 0.0])?;
    let corners = [
        [x + RISE, y - HALF_WIDTH, WALL / 2.0],
        [x + RISE + TOOTH_AXIAL, y - HALF_WIDTH, WALL / 2.0],
        [x, y + HALF_WIDTH, WALL / 2.0],
        [x + TOOTH_AXIAL, y + HALF_WIDTH, WALL / 2.0],
    ];
    feature(
        "solid.fillet",
        json!({
            "body": tooth, "name": format!("{tooth} rounded tips"), "edges": corners,
            "radius": 0.72, "tangent_chain": false
        }),
    )?;
    // The rounded outline is tangent through the wave and the four tip fillets.
    // Cutting the bed edge here keeps the later guide cuts and bridge intact.
    let tip = [x + TOOTH_AXIAL / 2.0, y + HALF_WIDTH, 0.0];
    chamfer(&tooth, "bed relief", [tip], rail.print_chamfer_mm, true)?;
    for (op, suffix, across, radius) in [
        ("join", "ball node", SEAT, BALL_RADIUS),
        ("cut", "ball socket", -SEAT, SOCKET_RADIUS),
    ] {
        feature(
            "solid.sphere",
            json!({
                "name": format!("{tooth} {suffix}"), "operation": op, "targets": [tooth],
                "center": [x + BALL_X, y + across, WALL / 2.0], "radius": radius
            }),
        )?;
    }
    bed_guides(&tooth, x, y)?;

    let tooth_pattern = format!("{label} tooth {{i}}");
    feature(
        "solid.pattern.rectangular",
        json!({
            "bodies": [tooth], "dir1": [1, 0, 0], "count1": rail.teeth_per_rail, "spacing1": PITCH,
            "body_name_template": tooth_pattern, "name": format!("{label} tooth repeat")
        }),
    )?;
    box_feature(
        &format!("{body} flexible bridge"),
        [x + first, y - BRIDGE_WIDTH / 2.0, 0.0],
        [last - first, BRIDGE_WIDTH, rail.bridge_thickness_mm],
        "new",
        &body,
    )?;
    let mut tools = vec![tooth];
    tools.extend((1..rail.teeth_per_rail).map(|index| format!("{label} tooth {index}")));
    feature(
        "solid.combine",
        json!({"target": body, "tools": tools, "operation": "join", "name": format!("{body} tooth and bridge union")}),
    )?;

    let mut pattern = json!({
        "bodies": [body], "body_name_template": format!("{label} {{i}}"),
        "body_name_start": 2, "name": format!("{label} three cyclic sides")
    });
    let command = match input.layout {
        Layout::Flat => {
            pattern["dir1"] = json!([0, 1, 0]);
            pattern["count1"] = json!(3);
            pattern["spacing1"] = json!(ROW_SPACING);
            "solid.pattern.rectangular"
        }
        Layout::Closed => {
            pattern["axis"] = json!({"origin": [x, 0, ROD_APOTHEM], "dir": [1, 0, 0]});
            pattern["count"] = json!(3);
            pattern["angle"] = json!(360);
            "solid.pattern.circular"
        }
    };
    feature(command, pattern)?;
    let bodies = (1..=3).map(|i| format!("{label} {i}")).collect::<Vec<_>>();
    let measurement = checked_bodies(&bodies)?;
    Ok(json!({
        "bodies": bodies,
        "length_mm": rail.length(),
        "print_chamfer_mm": rail.print_chamfer_mm,
        "measurement": measurement
    }))
}

// Roofs slope inward over the two shallow guides. The solid centre between
// them is flush with the flexible bridge, which can start on the first layer.
fn bed_guides(body: &str, x: f64, y: f64) -> Result<(), PluginError> {
    let plane = Plane {
        origin: [x - 1.0, y, 0.0],
        along: [0.0, 1.0, 0.0],
        across: [0.0, 0.0, 1.0],
        depth_sign: 1.0,
    };
    for (i, center) in GROOVE_CENTERS.into_iter().enumerate() {
        let name = format!("{body} guide groove {}", i + 1);
        let points = [
            [center - GROOVE_HALF_WIDTH - 0.2, -0.2],
            [center + GROOVE_HALF_WIDTH + 0.2, -0.2],
            [center + GROOVE_ROOF_HALF_WIDTH, GROOVE_DEPTH],
            [center - GROOVE_ROOF_HALF_WIDTH, GROOVE_DEPTH],
        ];
        let sketch = profile(&plane, &format!("{name} profile"), points, None)?;
        feature(
            "solid.extrude",
            json!({
                "sketch": sketch, "distance": PITCH + 2.0, "name": name,
                "operation": "cut", "targets": [body]
            }),
        )?;
    }
    Ok(())
}

fn tooth_blank(body: &str, origin: [f64; 3]) -> Result<(), PluginError> {
    let created = host(
        "sketch.create",
        json!({
            "name": format!("{body} wave profile"),
            "plane": {"origin": origin, "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}
        }),
    )?;
    let sketch = required_id(&created, "sketch")?;
    let front = wave_controls();
    let back = front.map(|[x, y]| [x + TOOTH_AXIAL, y]);
    for (a, b, y) in [
        (front[0], back[0], -HALF_WIDTH),
        (front[3], back[3], HALF_WIDTH),
    ] {
        let seat = host(
            "sketch.line",
            json!({
                "points": [a, [a[0], y], [b[0], y], b], "infer": false
            }),
        )?;
        host(
            "sketch.constraint.fix",
            json!({"entities": seat["created"]["points"], "fixed": true}),
        )?;
    }
    let mut curves = Vec::with_capacity(2);
    for points in [front, back] {
        let curve = host(
            "sketch.spline.control_point",
            json!({"points": points, "degree": 3}),
        )?;
        curves.push(curve["created"]["curves"][0].clone());
    }
    let state = host(
        "sketch.constraint.fix",
        json!({"entities": curves, "fixed": true}),
    )?;
    if state["sketch"]["dof"].as_u64() != Some(0) {
        return Err(invalid(
            "geometry",
            "The tooth wave sketch was not fully constrained.",
        ));
    }
    host("sketch.finish", json!({}))?;
    feature(
        "solid.extrude",
        json!({
            "sketch": sketch, "distance": WALL, "operation": "new", "body_name": body, "name": body
        }),
    )
}

pub(super) fn slider(params: Value) -> Result<Value, PluginError> {
    let settings: SliderSettings = from_value("params", params)?;
    let settings = settings.validate().map_err(geometry_input)?;
    let (label, x) = next_location("Y-Zipper slider")?;
    let names = [format!("{label} converger"), format!("{label} separator")];
    // Lay both modules on their wide flange. Rotation about X keeps each
    // print transform rigid and leaves the mating handedness intact.
    converger(&names[0], [x + 57.0, 58.0], settings)?;
    separator(&names[1], [x + 170.0, 58.0], settings)?;
    let measurement = checked_bodies(&names)?;
    Ok(json!({
        "bodies": names, "lock_rotation_deg": LOCK_TURN,
        "running_clearance_mm": settings.running_clearance_mm,
        "print_chamfer_mm": settings.print_chamfer_mm,
        "measurement": measurement
    }))
}

#[derive(Clone, Copy)]
struct OnBed {
    center: [f64; 2],
    top: f64,
}

impl OnBed {
    fn ring(self, z: f64, points: impl AsRef<[[f64; 2]]>) -> ([f64; 3], Vec<[f64; 2]>) {
        let xy = points
            .as_ref()
            .iter()
            .rev()
            .map(|&[x, y]| [x, -y])
            .collect();
        ([self.center[0], self.center[1], self.top - z], xy)
    }

    fn point(self, xy: [f64; 2], z: f64) -> [f64; 3] {
        [self.center[0] + xy[0], self.center[1] - xy[1], self.top - z]
    }

    fn bed_chamfer(
        self,
        body: &str,
        outline: [[f64; 2]; 6],
        distance: f64,
    ) -> Result<(), PluginError> {
        let midpoints: [_; 6] = std::array::from_fn(|i| {
            let [x1, y1] = outline[i];
            let [x2, y2] = outline[(i + 1) % outline.len()];
            self.point([(x1 + x2) / 2.0, (y1 + y2) / 2.0], self.top)
        });
        chamfer(body, "bed flange relief", midpoints, distance, false)
    }

    fn loft<const N: usize>(
        self,
        body: &str,
        name: &str,
        operation: &str,
        ends: [(f64, [[f64; 2]; N]); 2],
    ) -> Result<(), PluginError> {
        let mut sketches = [0; 2];
        for (i, (z, outline)) in ends.into_iter().enumerate() {
            let (origin, points) = self.ring(z, outline);
            sketches[i] = profile(
                &plane(origin),
                &format!("{name} section {}", i + 1),
                points,
                None,
            )?;
        }
        let mut args = json!({
            "sections": sketches.map(|sketch| json!({"sketch": sketch})), "name": name,
            "operation": operation
        });
        set_target(&mut args, body, operation);
        feature("solid.loft", args)
    }

    fn extrude(
        self,
        body: &str,
        name: &str,
        op: &str,
        z: [f64; 2],
        outline: impl AsRef<[[f64; 2]]>,
    ) -> Result<(), PluginError> {
        let (origin, points) = self.ring(z[1], outline);
        prism(body, name, origin, points, z[1] - z[0], op)
    }

    fn cylinder(
        self,
        body: &str,
        name: &str,
        op: &str,
        xy: [f64; 2],
        z: [f64; 2],
        radius: f64,
    ) -> Result<(), PluginError> {
        let mut args = json!({
            "name": name, "operation": op, "base": self.point(xy, z[1]),
            "height": z[1] - z[0], "radius": radius
        });
        set_target(&mut args, body, op);
        feature("solid.cylinder", args)
    }
}

fn converger(body: &str, center: [f64; 2], settings: SliderSettings) -> Result<(), PluginError> {
    let clearance = settings.running_clearance_mm;
    let bed = OnBed {
        center,
        top: MOUTH_Z,
    };
    let shoulder = flange(26.0, 7.0);
    let lip = HEAD_TOP + 0.32;
    bed.extrude(
        body,
        &format!("{body} locking flange"),
        "new",
        [lip, MOUTH_Z],
        shoulder,
    )?;
    bed.bed_chamfer(body, shoulder, settings.print_chamfer_mm)?;
    bed.loft(
        body,
        &format!("{body} flared shell"),
        "join",
        [(0.0, flange(12.1, 2.2)), (lip + 0.2, shoulder)],
    )?;
    let apron = [-0.2, MOUTH_Z + 0.2];
    bed.loft(
        body,
        &format!("{body} three rail guide passage"),
        "cut",
        apron.map(|z| (z, converger_passage(z, clearance))),
    )?;
    let outline = converger_passage(MOUTH_Z, clearance);
    let points_per_side = outline.len() / 3;
    let inlet: [_; 6] = std::array::from_fn(|i| {
        // The two shoulder edges flank the guide keys on each side.
        let side = i / 2;
        let edge = side * points_per_side + (i % 2) * (points_per_side - 2);
        let [ax, ay] = outline[edge];
        let [bx, by] = outline[edge + 1];
        bed.point([(ax + bx) / 2.0, (ay + by) / 2.0], MOUTH_Z)
    });
    chamfer(
        body,
        "rail inlet lead-in",
        inlet,
        settings.print_chamfer_mm,
        false,
    )?;

    for i in 0..3 {
        let name = format!("{body} bayonet {}", i + 1);
        let stem = STEM_RADIUS + clearance;
        let head = HEAD_RADIUS + clearance;
        bed.cylinder(
            body,
            &format!("{name} entry"),
            "cut",
            pin_center(i, -LOCK_TURN),
            [0.0, MOUTH_Z + 0.2],
            head,
        )?;
        bed.extrude(
            body,
            &format!("{name} stem track"),
            "cut",
            [lip, MOUTH_Z + 0.2],
            lock_slot(i, stem),
        )?;
        bed.extrude(
            body,
            &format!("{name} open head track"),
            "cut",
            [0.0, lip + 0.02],
            lock_slot(i, head),
        )?;
    }
    Ok(())
}

fn separator(body: &str, center: [f64; 2], settings: SliderSettings) -> Result<(), PluginError> {
    let clearance = settings.running_clearance_mm;
    let bed = OnBed {
        center,
        top: SEPARATOR_TOP,
    };
    let flange_outline = flange(27.0, 7.0);
    bed.extrude(
        body,
        &format!("{body} flange and three spokes"),
        "new",
        [MOUTH_Z, SEPARATOR_TOP],
        flange_outline,
    )?;
    bed.bed_chamfer(body, flange_outline, settings.print_chamfer_mm)?;
    bed.loft(
        body,
        &format!("{body} spreading ramp"),
        "join",
        [0.6, MOUTH_Z + 0.25].map(|z| (z, triangle(rail_apothem(z) - WALL - clearance))),
    )?;
    for i in 0..3 {
        bed.loft(
            body,
            &format!("{body} rail outlet {}", i + 1),
            "cut",
            [MOUTH_Z - 0.2, SEPARATOR_TOP + 0.2].map(|z| (z, separator_channel(i, z, clearance))),
        )?;
        let xy = pin_center(i, 0.0);
        let name = format!("{body} lock pin {}", i + 1);
        let taper_start = HEAD_TOP + 0.04;
        let taper_end = taper_start - (HEAD_RADIUS - STEM_RADIUS);
        bed.cylinder(
            body,
            &format!("{name} stem"),
            "join",
            xy,
            [HEAD_TOP - 0.1, MOUTH_Z + 0.25],
            STEM_RADIUS,
        )?;
        feature(
            "solid.cone",
            json!({
                "name": format!("{name} self-supporting shoulder"),
                "base": bed.point(xy, taper_start), "height": taper_start - taper_end,
                "radius": STEM_RADIUS, "top_radius": HEAD_RADIUS,
                "operation": "join", "targets": [body]
            }),
        )?;
        bed.cylinder(
            body,
            &format!("{name} head"),
            "join",
            xy,
            [HEAD_BOTTOM, taper_end + 0.03],
            HEAD_RADIUS,
        )?;
    }
    Ok(())
}

// Arc sector for the stem and the wider head underneath it. The round entry
// bore intersects both sectors; the far walls of the sectors act as stops.
fn lock_slot(pin: usize, radius: f64) -> [[f64; 2]; 18] {
    let stop = (radius / PIN_ORBIT).asin().to_degrees();
    std::array::from_fn(|i| {
        let outer = i >= 9;
        let step = if outer { 17 - i } else { i };
        let angle = -LOCK_TURN + (LOCK_TURN + stop) * step as f64 / 8.0;
        let [x, y] = pin_center(pin, angle);
        let r = if outer {
            PIN_ORBIT + radius
        } else {
            PIN_ORBIT - radius
        };
        [r * x / PIN_ORBIT, r * y / PIN_ORBIT]
    })
}

fn plane(origin: [f64; 3]) -> Plane {
    Plane {
        origin,
        along: [1.0, 0.0, 0.0],
        across: [0.0, 1.0, 0.0],
        depth_sign: 1.0,
    }
}

fn prism(
    body: &str,
    name: &str,
    origin: [f64; 3],
    points: impl AsRef<[[f64; 2]]>,
    depth: f64,
    operation: &str,
) -> Result<(), PluginError> {
    let sketch = profile(&plane(origin), &format!("{name} profile"), points, None)?;
    let mut args =
        json!({"sketch": sketch, "distance": depth, "name": name, "operation": operation});
    set_target(&mut args, body, operation);
    feature("solid.extrude", args)
}

fn box_feature(
    name: &str,
    corner: [f64; 3],
    [length, width, height]: [f64; 3],
    operation: &str,
    body: &str,
) -> Result<(), PluginError> {
    let mut args = json!({"name": name, "corner": corner, "length": length, "width": width, "height": height, "operation": operation});
    set_target(&mut args, body, operation);
    feature("solid.box", args)
}

fn set_target(args: &mut Value, body: &str, operation: &str) {
    if operation == "new" {
        args["body_name"] = json!(body);
    } else {
        args["targets"] = json!([body]);
    }
}

fn feature(command: &str, args: Value) -> Result<(), PluginError> {
    required_id(&host(command, args)?, "feature")?;
    Ok(())
}

fn chamfer(
    body: &str,
    name: &str,
    edges: impl AsRef<[[f64; 3]]>,
    distance: f64,
    tangent_chain: bool,
) -> Result<(), PluginError> {
    // A zero setting retains the exact nominal profiles.
    if distance == 0.0 {
        return Ok(());
    }
    feature(
        "solid.chamfer",
        json!({
            "body": body, "name": format!("{body} {name}"), "edges": edges.as_ref(),
            "distance": distance, "tangent_chain": tangent_chain
        }),
    )
}

fn next_location(prefix: &str) -> Result<(String, f64), PluginError> {
    let measurement = host("inspect.measure", json!({}))?;
    let bodies = measurement["bodies"]
        .as_array()
        .ok_or_else(|| invalid("geometry", "Could not measure the current design."))?;
    let design = host(
        "document.inspect",
        json!({"timeline": "summary", "bodies": false}),
    )?;
    let timeline = design["timeline"]
        .as_array()
        .ok_or_else(|| invalid("geometry", "Could not inspect the current timeline."))?;
    let right = bodies
        .iter()
        .filter_map(|body| body["bbox"]["max"][0].as_f64())
        .fold(0.0, f64::max);
    for id in 1..=bodies.len() + timeline.len() + 1 {
        let label = format!("{prefix} {id:02}");
        let namespace = format!("{label} ");
        if !bodies.iter().chain(timeline).any(|item| {
            item["name"]
                .as_str()
                .is_some_and(|name| name.starts_with(&namespace))
        }) {
            return Ok((label, right + 5.0));
        }
    }
    Err(invalid("geometry", "Could not allocate a body name."))
}

fn checked_bodies(bodies: &[String]) -> Result<Value, PluginError> {
    let measured = host("inspect.measure", json!({"bodies": bodies}))?;
    if measured["body_count"].as_u64() != Some(bodies.len() as u64)
        || measured["bodies"].as_array().is_none_or(|parts| {
            parts.iter().any(|part| {
                part["closed"] != true
                    || part["volume_mm3"]
                        .as_f64()
                        .is_none_or(|volume| volume <= 0.0)
            })
        })
    {
        return Err(invalid(
            "geometry",
            "Every generated part must be a closed, positive-volume solid.",
        ));
    }
    Ok(measured)
}
