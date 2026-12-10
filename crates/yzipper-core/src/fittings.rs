//! Straight Y-Zipper accessory profiles, expressed in the XY print plane.
use serde::{Deserialize, Serialize};

use crate::{Design, Invalid, SQRT_3, invalid, range};

const COS_120: f64 = -0.5;
const SIN_120: f64 = SQRT_3 / 2.0;
const FIRST_LAYER_OVERLAP: f64 = 0.8;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FittingKind {
    Slider,
    Joint,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct SectionSize {
    pub width_mm: f64,
    pub tooth_depth_mm: f64,
}

impl From<&Design> for SectionSize {
    fn from(design: &Design) -> Self {
        Self {
            width_mm: design.width_mm,
            tooth_depth_mm: design.tooth_depth_mm,
        }
    }
}

impl SectionSize {
    fn radius(self) -> f64 {
        self.width_mm / (2.0 * SQRT_3)
    }

    fn validate(self, fit: f64) -> Result<(), Invalid> {
        range("width_mm", self.width_mm, 8.0, 100.0, "mm")?;
        range("tooth_depth_mm", self.tooth_depth_mm, 0.8, 10.0, "mm")?;
        range("fit_clearance_mm", fit, 0.15, 1.0, "mm")?;
        if self.radius() - self.tooth_depth_mm - fit < 1.0 {
            return Err(invalid(
                "width_mm",
                "Increase section width or reduce tooth depth to leave an internal passage of at least 2 mm diameter.",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SliderSettings {
    pub guide_length_mm: f64,
    pub mouth_spread_mm: f64,
    pub wall_thickness_mm: f64,
    pub fit_clearance_mm: f64,
}

impl Default for SliderSettings {
    fn default() -> Self {
        Self {
            guide_length_mm: 36.0,
            mouth_spread_mm: 6.5,
            wall_thickness_mm: 2.4,
            fit_clearance_mm: 0.35,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct JointSettings {
    pub insertion_mm: f64,
    pub fit_clearance_mm: f64,
}

impl Default for JointSettings {
    fn default() -> Self {
        Self {
            insertion_mm: 14.0,
            fit_clearance_mm: 0.25,
        }
    }
}

/// A single continuous guide with three entry passages and a common throat.
/// All section profiles are affine in station, so the CAD lofts may be straight.
#[derive(Debug, Serialize)]
pub struct SliderPlan {
    pub section: SectionSize,
    pub settings: SliderSettings,
    pub outside_xy_mm: [f64; 2],
    pub rib_height_mm: f64,
    pub rib_width_mm: f64,
    #[serde(skip)]
    ramp_half: f64,
}

impl SliderPlan {
    pub fn new(section: SectionSize, settings: SliderSettings) -> Result<Self, Invalid> {
        section.validate(settings.fit_clearance_mm)?;
        range(
            "guide_length_mm",
            settings.guide_length_mm,
            18.0,
            120.0,
            "mm",
        )?;
        range("mouth_spread_mm", settings.mouth_spread_mm, 3.0, 22.0, "mm")?;
        range(
            "wall_thickness_mm",
            settings.wall_thickness_mm,
            1.6,
            8.0,
            "mm",
        )?;
        let rib_height_mm = 3.0_f64.min(settings.guide_length_mm * 0.12).min(
            settings.guide_length_mm * settings.wall_thickness_mm
                / (3.0 * settings.mouth_spread_mm),
        );
        if rib_height_mm < 1.2 || 2.0 * settings.mouth_spread_mm > settings.guide_length_mm {
            return Err(invalid(
                "guide_length_mm",
                "Lengthen the guide or reduce the mouth spread. Keep the corner taper at or below 45 degrees and the entry ribs at least 1.2 mm tall.",
            ));
        }
        let rib_width_mm = (0.8 * settings.wall_thickness_mm).clamp(1.8, 3.0);
        let spread_at_rib_end =
            settings.mouth_spread_mm * (1.0 - rib_height_mm / settings.guide_length_mm);
        if spread_at_rib_end
            <= section.tooth_depth_mm + rib_width_mm / (2.0 * SIN_120) + settings.fit_clearance_mm
        {
            return Err(invalid(
                "mouth_spread_mm",
                "Widen the inlet or lower the tooth depth so all three strips clear the entry ribs.",
            ));
        }
        let ramp_half = 0.76
            * (section.width_mm / 2.0
                - (section.tooth_depth_mm + settings.fit_clearance_mm) / SIN_120);
        if ramp_half * 0.60 < 1.4 {
            return Err(invalid(
                "width_mm",
                "Increase section width to leave space for the throat guide faces.",
            ));
        }
        let r = section.radius()
            + settings.mouth_spread_mm
            + section.tooth_depth_mm / 2.0
            + settings.fit_clearance_mm
            + settings.wall_thickness_mm;
        Ok(Self {
            section,
            settings,
            outside_xy_mm: [2.0 * SQRT_3 * r, 3.0 * r],
            rib_height_mm,
            rib_width_mm,
            ramp_half,
        })
    }

    pub fn spread_at(&self, z: f64) -> f64 {
        self.settings.mouth_spread_mm * (1.0 - z / self.settings.guide_length_mm)
    }

    pub fn outside(&self, z: f64) -> [[f64; 2]; 3] {
        triangle(self.corner_radius(z) + self.settings.wall_thickness_mm)
    }

    fn centre_radius(&self, z: f64) -> f64 {
        self.section.radius() + self.spread_at(z) + self.settings.fit_clearance_mm
    }

    fn corner_radius(&self, z: f64) -> f64 {
        self.centre_radius(z) + self.section.tooth_depth_mm / 2.0
    }

    fn core_radius(&self, z: f64) -> f64 {
        self.section.radius() + self.spread_at(z)
            - self.section.tooth_depth_mm
            - self.settings.fit_clearance_mm
    }

    /// The broad corners clear the neighbouring strip's tooth tips. Narrow
    /// flats near the centres of the sides bring the strips to the throat.
    pub fn passage(&self, z: f64) -> [[f64; 2]; 15] {
        let centre = self.centre_radius(z);
        let corner = self.corner_radius(z);
        let pad = 0.60 * self.ramp_half;
        let side = [
            [-SQRT_3 * corner, corner],
            [-self.ramp_half, corner],
            [-pad, centre],
            [pad, centre],
            [self.ramp_half, corner],
        ];
        std::array::from_fn(|i| turn(side[i % 5], i / 5))
    }

    pub fn core(&self, z: f64) -> [[f64; 2]; 3] {
        triangle(self.core_radius(z))
    }

    pub fn rib(&self, seam: usize) -> [[f64; 2]; 4] {
        let half = self.rib_width_mm / 2.0;
        // The entry rib has enough overlap into the inner triangular wedge
        // throughout its full height, including at the rib's edge.
        let inside =
            2.0 * self.core_radius(self.rib_height_mm) - half / SQRT_3 - FIRST_LAYER_OVERLAP;
        let outside = 2.0 * self.corner_radius(0.0) + self.settings.wall_thickness_mm * 0.5;
        [
            [-half, -inside],
            [-half, -outside],
            [half, -outside],
            [half, -inside],
        ]
        .map(|point| turn(point, seam))
    }

    /// A conservative solid envelope of one moving strip, including both
    /// lobes at once. Used by the host test to check the full guide length.
    pub fn strip_envelope(&self, strip: usize, z: f64) -> [[f64; 2]; 4] {
        let half = self.section.width_mm / 2.0;
        let face = self.section.radius() + self.spread_at(z);
        let inside = face - self.section.tooth_depth_mm;
        [[-half, inside], [half, inside], [half, face], [-half, face]]
            .map(|point| turn(point, strip))
    }
}

#[derive(Debug, Serialize)]
pub struct JointPlan {
    pub section: SectionSize,
    pub settings: JointSettings,
    pub length_mm: f64,
    pub shoulder_width_mm: f64,
    pub seat_interval_mm: [f64; 2],
    pub profiles_mm: [[f64; 2]; 8],
}

impl JointPlan {
    pub fn new(section: SectionSize, settings: JointSettings) -> Result<Self, Invalid> {
        section.validate(settings.fit_clearance_mm)?;
        range("insertion_mm", settings.insertion_mm, 6.0, 60.0, "mm")?;
        let shank = section.radius() - section.tooth_depth_mm - settings.fit_clearance_mm;
        let tip = shank - (shank * 0.25).min(0.9);
        let shoulder = section.radius() + 0.5;
        let ramp = 2.0 * (shoulder - shank);
        let length = 2.0 * (settings.insertion_mm + ramp) + 2.0;
        let left = settings.insertion_mm;
        let right = length - left;
        Ok(Self {
            section,
            settings,
            length_mm: length,
            shoulder_width_mm: 2.0 * SQRT_3 * shoulder,
            seat_interval_mm: [left, right],
            profiles_mm: [
                [0.0, tip],
                [2.0, shank],
                [left, shank],
                [left + ramp, shoulder],
                [right - ramp, shoulder],
                [right, shank],
                [length - 2.0, shank],
                [length, tip],
            ],
        })
    }
}

pub fn triangle(apothem: f64) -> [[f64; 2]; 3] {
    [
        [-SQRT_3 * apothem, apothem],
        [SQRT_3 * apothem, apothem],
        [0.0, -2.0 * apothem],
    ]
}

fn turn(point: [f64; 2], side: usize) -> [f64; 2] {
    let [x, y] = point;
    let [sin, cos] = [[0.0, 1.0], [-SIN_120, COS_120], [SIN_120, COS_120]][side];
    [cos * x - sin * y, sin * x + cos * y]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_dimensions_leave_walls_and_rooms_for_each_entry() {
        let plan = SliderPlan::new((&Design::default()).into(), SliderSettings::default()).unwrap();
        assert!(plan.outside_xy_mm.iter().all(|x| *x < 70.0));
        let length = plan.settings.guide_length_mm;
        assert!((plan.spread_at(length / 2.0) - plan.settings.mouth_spread_mm / 2.0).abs() < 1e-9);
        assert_eq!(plan.spread_at(length), 0.0);
        for station in [0.0, plan.rib_height_mm, length / 2.0, length] {
            let wall = plan.outside(station)[0][1] - plan.passage(station)[0][1];
            assert!((wall - plan.settings.wall_thickness_mm).abs() < 1e-9);
            let slot = plan.passage(station)[2][1] - plan.core(station)[0][1];
            assert!(
                (slot - plan.section.tooth_depth_mm - 2.0 * plan.settings.fit_clearance_mm).abs()
                    < 1e-9
            );
        }
    }

    #[test]
    fn joint_seats_are_symmetric_and_outer_ramps_are_printable_upright() {
        let plan = JointPlan::new((&Design::default()).into(), JointSettings::default()).unwrap();
        assert_eq!(plan.seat_interval_mm[0], plan.settings.insertion_mm);
        assert!(
            (plan.seat_interval_mm[0] + plan.seat_interval_mm[1] - plan.length_mm).abs() < 1e-9
        );
        for span in plan.profiles_mm.windows(2) {
            assert!(span[1][0] > span[0][0]);
            assert!(2.0 * (span[1][1] - span[0][1]).abs() <= span[1][0] - span[0][0] + 1e-9);
        }
    }

    #[test]
    fn restrictive_sections_and_thin_slider_ribs_are_rejected() {
        assert!(
            JointPlan::new(
                SectionSize {
                    width_mm: 8.0,
                    tooth_depth_mm: 3.0
                },
                JointSettings::default()
            )
            .is_err()
        );
        let size = (&Design::default()).into();
        let bad = SliderSettings {
            mouth_spread_mm: 3.0,
            ..SliderSettings::default()
        };
        assert_eq!(
            SliderPlan::new(size, bad).unwrap_err().field,
            "mouth_spread_mm"
        );
        let bad = SliderSettings {
            guide_length_mm: 20.0,
            mouth_spread_mm: 18.0,
            ..SliderSettings::default()
        };
        assert_eq!(
            SliderPlan::new(size, bad).unwrap_err().field,
            "guide_length_mm"
        );
    }
}
