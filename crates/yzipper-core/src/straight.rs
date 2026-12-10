//! Straight Y-Zipper geometry based on the tooth cluster in Y-zippers.gh and
//! the mechanism in Li et al., CHI 2026, figures 3 and 4.

use serde::{Deserialize, Serialize};

use crate::Invalid;

pub const PITCH: f64 = 8.0;
pub const WALL: f64 = 4.8;
pub const ROD_APOTHEM: f64 = 8.1;
pub const TOOTH_AXIAL: f64 = 3.55;
pub const AXIAL_GAP: f64 = 0.48;
pub const RISE: f64 = TOOTH_AXIAL + AXIAL_GAP;
pub const BALL_RADIUS: f64 = 1.2;
pub const SOCKET_RADIUS: f64 = 1.5;
pub const BALL_X: f64 = TOOTH_AXIAL - 0.15;
pub const GROOVE_DEPTH: f64 = 0.8;
pub const GROOVE_HALF_WIDTH: f64 = 1.2;
pub const GROOVE_ROOF_HALF_WIDTH: f64 = 0.35;
pub const BRIDGE_WIDTH: f64 = 5.2;
pub const GROOVE_CENTERS: [f64; 2] = [
    -BRIDGE_WIDTH / 2.0 - GROOVE_HALF_WIDTH,
    BRIDGE_WIDTH / 2.0 + GROOVE_HALF_WIDTH,
];
pub const ROW_SPACING: f64 = 30.0;
pub const PRINT_CHAMFER: f64 = 0.3;
pub const MAX_PRINT_CHAMFER: f64 = 0.5;

const ROOT_3: f64 = 1.732_050_807_568_877_2;
// The two mid-wall planes of neighbouring strips intersect on this line.
// Seating the ball and socket here makes all three pairs concentric when closed.
pub const SEAT: f64 = (ROD_APOTHEM - WALL / 2.0) * ROOT_3;
pub const HALF_WIDTH: f64 = SEAT + 2.1;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct RailSettings {
    pub teeth_per_rail: u32,
    pub bridge_thickness_mm: f64,
    pub print_chamfer_mm: f64,
}

impl Default for RailSettings {
    fn default() -> Self {
        Self {
            teeth_per_rail: 8,
            bridge_thickness_mm: 0.8,
            print_chamfer_mm: PRINT_CHAMFER,
        }
    }
}

impl RailSettings {
    pub fn validate(self) -> Result<Self, Invalid> {
        if !(3..=24).contains(&self.teeth_per_rail) {
            return Err(Invalid {
                field: "teeth_per_rail",
                reason: "Choose 3 to 24 complete teeth per rail.".into(),
            });
        }
        if !(0.4..=2.0).contains(&self.bridge_thickness_mm) {
            return Err(Invalid {
                field: "bridge_thickness_mm",
                reason: "Choose a bridge thickness from 0.4 to 2.0 mm.".into(),
            });
        }
        Ok(Self {
            print_chamfer_mm: validate_print_chamfer(self.print_chamfer_mm)?,
            ..self
        })
    }

    pub fn length(self) -> f64 {
        f64::from(self.teeth_per_rail - 1) * PITCH + RISE + TOOTH_AXIAL
    }

    pub fn bridge_ends(self) -> [f64; 2] {
        let half_pitch = (RISE + TOOTH_AXIAL) / 2.0;
        [half_pitch - 0.9, self.length() - half_pitch + 0.9]
    }
}

// The sweep follows the left and right offset stations of the Grasshopper tooth.
// Keep flat seats at the two ends and a smooth rise across the middle. All teeth
// have the same handedness: each positive end supports the next strip's negative
// end in the closed triangular section.
pub fn wave_controls() -> [[f64; 2]; 4] {
    [[RISE, -5.25], [RISE, -1.75], [0.0, 1.75], [0.0, 5.25]]
}

pub const MOUTH_Z: f64 = 13.0;
pub const SEPARATOR_TOP: f64 = 16.2;
pub const HEAD_RADIUS: f64 = 2.15;
pub const STEM_RADIUS: f64 = 1.35;
pub const PIN_ORBIT: f64 = 37.4;
pub const LOCK_TURN: f64 = 8.0;
pub const HEAD_BOTTOM: f64 = 10.0;
pub const HEAD_TOP: f64 = 11.1;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SliderSettings {
    pub running_clearance_mm: f64,
    pub print_chamfer_mm: f64,
}

impl Default for SliderSettings {
    fn default() -> Self {
        Self {
            running_clearance_mm: 0.38,
            print_chamfer_mm: PRINT_CHAMFER,
        }
    }
}

impl SliderSettings {
    pub fn validate(self) -> Result<Self, Invalid> {
        if !(0.25..=0.60).contains(&self.running_clearance_mm) {
            return Err(Invalid {
                field: "running_clearance_mm",
                reason: "Choose a running clearance from 0.25 to 0.60 mm.".into(),
            });
        }
        Ok(Self {
            print_chamfer_mm: validate_print_chamfer(self.print_chamfer_mm)?,
            ..self
        })
    }
}

fn validate_print_chamfer(distance: f64) -> Result<f64, Invalid> {
    if !(0.0..=MAX_PRINT_CHAMFER).contains(&distance) {
        return Err(Invalid {
            field: "print_chamfer_mm",
            reason: "Choose a chamfer from 0 to 0.5 mm.".into(),
        });
    }
    Ok((distance * 100.0).round() / 100.0)
}

pub fn rail_apothem(z: f64) -> f64 {
    // A common rail path for the separator ramp, converger and three guides.
    ROD_APOTHEM + 0.82 * z
}

pub fn face_point(face: usize, radial: f64, across: f64) -> [f64; 2] {
    let angle = (face as f64 * 120.0).to_radians();
    let (sin, cos) = angle.sin_cos();
    [cos * radial - sin * across, sin * radial + cos * across]
}

pub fn triangle(apothem: f64) -> [[f64; 2]; 3] {
    std::array::from_fn(|i| face_point(i, apothem, ROOT_3 * apothem))
}

pub fn flange(apothem: f64, corner_clip: f64) -> [[f64; 2]; 6] {
    std::array::from_fn(|i| {
        let u = ROOT_3 * apothem - corner_clip;
        face_point(i / 2, apothem, if i % 2 == 0 { -u } else { u })
    })
}

fn guide_keys(outer: f64, rail: f64, clearance: f64) -> [[f64; 2]; 8] {
    let tip = rail - GROOVE_DEPTH + clearance;
    std::array::from_fn(|i| {
        let center = GROOVE_CENTERS[i / 4];
        match i % 4 {
            0 => [outer, center - 0.75],
            1 => [tip, center - 0.35],
            2 => [tip, center + 0.35],
            _ => [outer, center + 0.75],
        }
    })
}

pub fn converger_passage(z: f64, clearance: f64) -> [[f64; 2]; 30] {
    // The adjacent tooth tips project past a face near the corners. Preserve
    // their clearance independently of the narrow running key at face centre.
    let r = rail_apothem(z) + 0.85 + clearance;
    let u = ROOT_3 * r - (2.0 + 0.74 * z);
    let [a, b, c, d, e, f, g, h] = guide_keys(r, rail_apothem(z), clearance);
    let stations = [[r, -u], a, b, c, d, e, f, g, h, [r, u]];
    std::array::from_fn(|i| {
        let [radial, across] = stations[i % stations.len()];
        face_point(i / stations.len(), radial, across)
    })
}

pub fn separator_channel(face: usize, z: f64, clearance: f64) -> [[f64; 2]; 12] {
    let r = rail_apothem(z);
    let outside = r + clearance;
    let inside = r - WALL - clearance;
    let u = HALF_WIDTH + clearance;
    let [a, b, c, d, e, f, g, h] = guide_keys(outside, r, clearance);
    [
        [inside, -u],
        [outside, -u],
        a,
        b,
        c,
        d,
        e,
        f,
        g,
        h,
        [outside, u],
        [inside, u],
    ]
    .map(|[radial, across]| face_point(face, radial, across))
}

pub fn pin_center(pin: usize, angle_offset: f64) -> [f64; 2] {
    let angle = (60.0 + pin as f64 * 120.0 + angle_offset).to_radians();
    [PIN_ORBIT * angle.cos(), PIN_ORBIT * angle.sin()]
}
