//! CAD-independent tooth profiles, validation and build-plate layout.

pub mod fittings;
pub mod straight;

use serde::{Deserialize, Serialize};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_TEETH: u32 = 96;
pub const MAX_TILES: u32 = 8;
pub const ROW_GAP: f64 = 4.0;
const SQRT_3: f64 = 1.732_050_807_568_877_2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Zipped,
    Flat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Path {
    #[default]
    Straight,
    Arc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Design {
    pub mode: Mode,
    pub path: Path,
    pub arc_radius_mm: f64,
    pub bend_angle_deg: f64,
    pub length_mm: f64,
    pub width_mm: f64,
    pub pitch_mm: f64,
    pub tooth_count: Option<u32>,
    pub tooth_depth_mm: f64,
    pub bridge_thickness_mm: f64,
    pub clearance_mm: f64,
    pub engagement_mm: f64,
    pub origin_x_mm: f64,
    pub origin_y_mm: f64,
    pub origin_z_mm: f64,
    pub heading_deg: f64,
    pub roll_deg: f64,
    pub bed_x_mm: f64,
    pub bed_y_mm: f64,
    pub bed_z_mm: f64,
    pub nozzle_mm: f64,
    pub layer_mm: f64,
    pub split: bool,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            mode: Mode::Zipped,
            path: Path::Straight,
            arc_radius_mm: 150.0,
            bend_angle_deg: 90.0,
            length_mm: 100.0,
            width_mm: 22.0,
            pitch_mm: 8.0,
            tooth_count: None,
            tooth_depth_mm: 2.0,
            bridge_thickness_mm: 0.6,
            clearance_mm: 0.25,
            engagement_mm: 2.0,
            origin_x_mm: 0.0,
            origin_y_mm: 0.0,
            origin_z_mm: 0.0,
            heading_deg: 0.0,
            roll_deg: 0.0,
            bed_x_mm: 256.0,
            bed_y_mm: 256.0,
            bed_z_mm: 256.0,
            nozzle_mm: 0.4,
            layer_mm: 0.2,
            split: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Coupon {
    Fit,
    Clearance,
    Bridge,
}

pub fn coupon_designs(coupon: Coupon) -> Vec<Design> {
    let flat = Design {
        mode: Mode::Flat,
        length_mm: 32.0,
        tooth_count: Some(4),
        ..Design::default()
    };
    match coupon {
        Coupon::Fit => vec![flat],
        Coupon::Clearance => [0.15, 0.20, 0.25, 0.30]
            .into_iter()
            .map(|clearance_mm| Design {
                clearance_mm,
                ..flat.clone()
            })
            .collect(),
        Coupon::Bridge => [0.4, 0.6, 0.8]
            .into_iter()
            .map(|bridge_thickness_mm| Design {
                bridge_thickness_mm,
                ..flat.clone()
            })
            .collect(),
    }
}

#[derive(Debug, PartialEq)]
pub struct Invalid {
    pub field: &'static str,
    pub reason: String,
}

fn invalid(field: &'static str, reason: impl Into<String>) -> Invalid {
    Invalid {
        field,
        reason: reason.into(),
    }
}

fn range(field: &'static str, value: f64, min: f64, max: f64, unit: &str) -> Result<(), Invalid> {
    if (min..=max).contains(&value) {
        return Ok(());
    }
    Err(invalid(
        field,
        format!("Use a finite value between {min} and {max} {unit}."),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tile {
    pub first_tooth: u32,
    pub tooth_count: u32,
    pub length_mm: f64,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub tooth_count: u32,
    pub actual_pitch_mm: f64,
    pub centreline_length_mm: f64,
    pub expected_bodies: u32,
    pub tiles: Vec<Tile>,
    pub warnings: Vec<&'static str>,
    #[serde(skip)]
    short_half: f64,
    #[serde(skip)]
    long_half: f64,
    #[serde(skip)]
    bridge_half: f64,
    #[serde(skip)]
    clearance: f64,
}

impl Design {
    pub fn validate(&self) -> Result<Plan, Invalid> {
        let ranges = [
            ("length_mm", self.length_mm, 8.0, 1500.0, "mm"),
            ("width_mm", self.width_mm, 8.0, 100.0, "mm"),
            ("pitch_mm", self.pitch_mm, 3.0, 50.0, "mm"),
            ("tooth_depth_mm", self.tooth_depth_mm, 0.8, 10.0, "mm"),
            (
                "bridge_thickness_mm",
                self.bridge_thickness_mm,
                0.2,
                5.0,
                "mm",
            ),
            ("clearance_mm", self.clearance_mm, 0.05, 1.0, "mm"),
            ("engagement_mm", self.engagement_mm, 0.5, 10.0, "mm"),
            ("origin_x_mm", self.origin_x_mm, -1.0e5, 1.0e5, "mm"),
            ("origin_y_mm", self.origin_y_mm, -1.0e5, 1.0e5, "mm"),
            ("origin_z_mm", self.origin_z_mm, -1.0e5, 1.0e5, "mm"),
            ("heading_deg", self.heading_deg, -360.0, 360.0, "deg"),
            ("roll_deg", self.roll_deg, -360.0, 360.0, "deg"),
            ("bed_x_mm", self.bed_x_mm, 20.0, 2000.0, "mm"),
            ("bed_y_mm", self.bed_y_mm, 20.0, 2000.0, "mm"),
            ("bed_z_mm", self.bed_z_mm, 20.0, 2000.0, "mm"),
            ("nozzle_mm", self.nozzle_mm, 0.15, 2.0, "mm"),
            ("layer_mm", self.layer_mm, 0.05, 1.0, "mm"),
        ];
        for (field, value, min, max, unit) in ranges {
            range(field, value, min, max, unit)?;
        }

        let length = self.centreline_length()?;
        let tooth_count = self
            .tooth_count
            .unwrap_or((length / self.pitch_mm).floor() as u32);
        if !(2..=MAX_TEETH).contains(&tooth_count) {
            return Err(invalid(
                "tooth_count",
                format!(
                    "Use 2–{MAX_TEETH} teeth per strip. Adjust length or pitch, or specify a count."
                ),
            ));
        }
        let pitch = length / f64::from(tooth_count);
        range("actual_pitch_mm", pitch, 3.0, 50.0, "mm")?;
        if self.clearance_mm * 8.0 >= pitch {
            return Err(invalid(
                "clearance_mm",
                "Use less than one eighth of the actual pitch.",
            ));
        }
        if self.bridge_thickness_mm >= self.tooth_depth_mm {
            return Err(invalid(
                "bridge_thickness_mm",
                "Make the bridge thinner than the teeth.",
            ));
        }
        if self.bridge_thickness_mm < self.layer_mm || self.tooth_depth_mm < 2.0 * self.layer_mm {
            return Err(invalid(
                "layer_mm",
                "Use at least one layer for the bridge and two for each tooth.",
            ));
        }

        // For adjacent 120-degree faces, the first overlap of two depth bands is
        // sqrt(3) * depth inward from the nominal side edge. The retracted edge
        // stays outside that overlap even at maximum tooth depth.
        let long_half = self.width_mm / 2.0;
        let short_half =
            long_half - self.engagement_mm.max(SQRT_3 * self.tooth_depth_mm) - self.clearance_mm;
        let bridge_half = (short_half * 0.60).min(self.width_mm * 0.20);
        if bridge_half < self.nozzle_mm || self.tooth_depth_mm - self.bridge_thickness_mm < 0.2 {
            return Err(invalid(
                "width_mm",
                "Increase section width or reduce tooth depth/engagement to leave two nozzle widths at the bridge and 0.2 mm above it.",
            ));
        }

        let tiles = self.tiles(tooth_count, pitch)?;
        let mut warnings =
            vec!["Experimental tooth profile. Measure fit and bridge fatigue on a printed coupon."];
        if tooth_count >= 32 {
            warnings.push("Many teeth. CAD recomputation and live preview can take longer.");
        }
        if tiles.len() > 1 {
            warnings.push("Tiles have plain cut ends. A joining fixture is required for an assembled long strip.");
        }
        if self.mode == Mode::Flat {
            warnings.push(
                "Each tile is a separate build plate. Export its three named strips together.",
            );
        }
        Ok(Plan {
            tooth_count,
            actual_pitch_mm: pitch,
            centreline_length_mm: length,
            expected_bodies: 3 * tiles.len() as u32,
            tiles,
            warnings,
            short_half,
            long_half,
            bridge_half,
            clearance: self.clearance_mm,
        })
    }

    fn centreline_length(&self) -> Result<f64, Invalid> {
        if self.path == Path::Straight {
            return Ok(self.length_mm);
        }
        if self.mode == Mode::Flat {
            return Err(invalid(
                "mode",
                "Use zipped for an arc. A curved strip needs a separate unfolding algorithm.",
            ));
        }
        range(
            "arc_radius_mm",
            self.arc_radius_mm,
            (2.0 * self.width_mm).max(20.0),
            2000.0,
            "mm",
        )?;
        range(
            "bend_angle_deg",
            self.bend_angle_deg.abs(),
            5.0,
            180.0,
            "deg in magnitude",
        )?;
        let length = self.arc_radius_mm * self.bend_angle_deg.to_radians().abs();
        range("centreline_length_mm", length, 8.0, 1500.0, "mm")?;
        Ok(length)
    }

    /// World rotation axis of a circular centreline, oriented in the sweep direction.
    pub fn arc_axis(&self) -> ([f64; 3], [f64; 3]) {
        let (sin_h, cos_h) = self.heading_deg.to_radians().sin_cos();
        let sign = self.bend_angle_deg.signum();
        let signed_radius = self.arc_radius_mm * sign;
        (
            [
                self.origin_x_mm - signed_radius * sin_h,
                self.origin_y_mm + signed_radius * cos_h,
                self.origin_z_mm,
            ],
            [0.0, 0.0, sign],
        )
    }

    /// A section frame at the given centreline distance along an exact circular arc.
    pub fn arc_plane(&self, strip: u32, station: f64) -> Plane {
        let initial = self.plane(strip, 0, 0.0);
        let (centre, axis) = self.arc_axis();
        let (sin_t, cos_t) = (station / self.arc_radius_mm * axis[2]).sin_cos();
        let rotate = |[x, y, z]: [f64; 3]| [x * cos_t - y * sin_t, x * sin_t + y * cos_t, z];
        let delta = rotate([
            initial.origin[0] - centre[0],
            initial.origin[1] - centre[1],
            0.0,
        ]);
        let [tx, ty, _] = rotate(initial.along);
        let across = rotate(initial.across);
        let outward = [
            ty * across[2],
            -tx * across[2],
            tx * across[1] - ty * across[0],
        ];
        Plane {
            origin: [
                centre[0] + delta[0],
                centre[1] + delta[1],
                initial.origin[2],
            ],
            along: across,
            across: outward,
            depth_sign: -1.0,
        }
    }

    fn tiles(&self, count: u32, pitch: f64) -> Result<Vec<Tile>, Invalid> {
        if self.mode == Mode::Flat
            && (self.width_mm * 3.0 + 4.0 * ROW_GAP > self.bed_y_mm
                || self.tooth_depth_mm > self.bed_z_mm)
        {
            return Err(invalid(
                "bed_y_mm",
                "Allow room for three strip rows, their margins and the tooth height.",
            ));
        }
        let capacity = if self.mode == Mode::Flat {
            ((self.bed_x_mm - 2.0 * ROW_GAP) / pitch + 1.0e-9).floor() as u32
        } else {
            count
        };
        if capacity < count && !self.split {
            return Err(invalid(
                "bed_x_mm",
                "Select split, reduce length, or increase the bed's X dimension.",
            ));
        }
        if capacity < 2 {
            return Err(invalid(
                "bed_x_mm",
                "Allow at least two pitches and the end margins on each plate.",
            ));
        }
        let plate_count = count.div_ceil(capacity);
        if plate_count > MAX_TILES {
            return Err(invalid(
                "bed_x_mm",
                format!("Use at most {MAX_TILES} build plates per design."),
            ));
        }
        let mut next = 0;
        let mut tiles = Vec::with_capacity(plate_count as usize);
        for i in 0..plate_count {
            let tile_count = count / plate_count + u32::from(i < count % plate_count);
            tiles.push(Tile {
                first_tooth: next,
                tooth_count: tile_count,
                length_mm: pitch * f64::from(tile_count),
            });
            next += tile_count;
        }
        Ok(tiles)
    }

    pub fn plane(&self, strip: u32, tile: u32, layout_y: f64) -> Plane {
        if self.mode == Mode::Flat {
            return Plane {
                origin: [
                    ROW_GAP,
                    layout_y
                        + ROW_GAP
                        + self.width_mm / 2.0
                        + f64::from(strip) * (self.width_mm + ROW_GAP)
                        + f64::from(tile) * (self.bed_y_mm + ROW_GAP),
                    0.0,
                ],
                along: [1.0, 0.0, 0.0],
                across: [0.0, -1.0, 0.0],
                depth_sign: -1.0,
            };
        }

        let (sin_h, cos_h) = self.heading_deg.to_radians().sin_cos();
        let (sin_r, cos_r) = (self.roll_deg + 120.0 * f64::from(strip))
            .to_radians()
            .sin_cos();
        let apothem = self.width_mm / (2.0 * SQRT_3);
        Plane {
            origin: [
                self.origin_x_mm + apothem * sin_r * sin_h,
                self.origin_y_mm - apothem * sin_r * cos_h,
                self.origin_z_mm + apothem * cos_r,
            ],
            along: [cos_h, sin_h, 0.0],
            across: [-sin_h * cos_r, cos_h * cos_r, sin_r],
            depth_sign: -1.0,
        }
    }
}

#[derive(Debug)]
pub struct Plane {
    pub origin: [f64; 3],
    pub along: [f64; 3],
    pub across: [f64; 3],
    pub depth_sign: f64,
}

impl Plan {
    pub fn arc_bridge_section(&self, thickness: f64) -> [[f64; 2]; 4] {
        section(-self.bridge_half, self.bridge_half, thickness)
    }

    /// Axial intervals and transverse profiles for the core and two curved lobes.
    pub fn arc_tooth_sections(&self, thickness: f64) -> [(f64, f64, [[f64; 2]; 4]); 3] {
        let a = self.clearance / 2.0;
        let center = self.actual_pitch_mm / 2.0;
        let b = self.actual_pitch_mm - a;
        let overlap = 0.2_f64.min(self.short_half / 3.0);
        [
            (a, b, section(-self.short_half, self.short_half, thickness)),
            (
                a,
                center - a,
                section(-self.long_half, -self.short_half + overlap, thickness),
            ),
            (
                center + a,
                b,
                section(self.short_half - overlap, self.long_half, thickness),
            ),
        ]
    }
    pub fn bridge(&self, tile: Tile) -> [[f64; 2]; 4] {
        [
            [0.0, -self.bridge_half],
            [tile.length_mm, -self.bridge_half],
            [tile.length_mm, self.bridge_half],
            [0.0, self.bridge_half],
        ]
    }

    /// An alternating pair of chamfered edge lobes. Adjacent strips have
    /// opposite lobe phases at a common seam because the sides are cyclic.
    pub fn teeth(&self, tile: Tile) -> impl Iterator<Item = [[f64; 2]; 10]> {
        (0..tile.tooth_count).map(|i| {
            let x = self.actual_pitch_mm * f64::from(i);
            let a = x + self.clearance / 2.0;
            let c = x + self.actual_pitch_mm / 2.0;
            let b = x + self.actual_pitch_mm - self.clearance / 2.0;
            let h = (self.actual_pitch_mm * 0.08).max(self.clearance / 2.0);
            let l = self.long_half;
            let s = self.short_half;
            [
                [a, -s],
                [a + h, -l],
                [c - self.clearance / 2.0 - h, -l],
                [c - self.clearance / 2.0, -s],
                [b, -s],
                [b, s],
                [b - h, l],
                [c + self.clearance / 2.0 + h, l],
                [c + self.clearance / 2.0, s],
                [a, s],
            ]
        })
    }
}

fn section(low: f64, high: f64, depth: f64) -> [[f64; 2]; 4] {
    [[low, -depth], [high, -depth], [high, 0.0], [low, 0.0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pitch_and_explicit_count() {
        let mut design = Design::default();
        let plan = design.validate().unwrap();
        assert_eq!(plan.tooth_count, 12);
        assert_eq!(plan.expected_bodies, 3);
        assert!((plan.actual_pitch_mm * 12.0 - 100.0).abs() < 1.0e-9);
        design.tooth_count = Some(10);
        assert_eq!(design.validate().unwrap().actual_pitch_mm, 10.0);
        design.tooth_count = Some(0);
        assert_eq!(design.validate().unwrap_err().field, "tooth_count");
    }

    #[test]
    fn flat_tiles_keep_every_tooth_and_fit_bed() {
        let d = Design {
            length_mm: 600.0,
            split: true,
            mode: Mode::Flat,
            ..Design::default()
        };
        let p = d.validate().unwrap();
        assert_eq!(p.tiles.len(), 3);
        let mut first = 0;
        for tile in &p.tiles {
            assert_eq!(tile.first_tooth, first);
            assert!(tile.length_mm + 2.0 * ROW_GAP <= d.bed_x_mm);
            first += tile.tooth_count;
        }
        assert_eq!(first, p.tooth_count);
        assert!(
            (p.tiles.iter().map(|tile| tile.length_mm).sum::<f64>() - d.length_mm).abs() < 1e-9
        );
        assert!(Design { split: false, ..d }.validate().is_err());
    }

    #[test]
    fn tooth_gaps_and_interlocking_phases() {
        let plan = Design::default().validate().unwrap();
        let teeth = plan.teeth(plan.tiles[0]).collect::<Vec<_>>();
        assert!(teeth[0][1][0] < teeth[0][2][0]);
        assert!(teeth[0][7][0] < teeth[0][6][0]);
        assert!(teeth[0][3][0] < teeth[0][8][0]);
        assert!((teeth[1][0][0] - teeth[0][4][0] - plan.clearance).abs() < 1e-9);
        assert!(plan.short_half > plan.bridge_half);
    }

    #[test]
    fn placement_has_120_degree_spacing_and_flat_rows_do_not_overlap() {
        let d = Design {
            heading_deg: 35.0,
            roll_deg: 10.0,
            ..Design::default()
        };
        let a = d.plane(0, 0, 0.0);
        let b = d.plane(1, 0, 0.0);
        let dot = |a: [f64; 3], b: [f64; 3]| -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() };
        assert!(dot(a.along, a.across).abs() < 1e-12);
        assert!((dot(a.across, b.across) + 0.5).abs() < 1e-12);
        let flat = Design {
            mode: Mode::Flat,
            ..d
        };
        assert_eq!(
            flat.plane(1, 0, 0.0).origin[1] - flat.plane(0, 0, 0.0).origin[1],
            flat.width_mm + ROW_GAP
        );
    }

    #[test]
    fn exact_circle_uses_arc_length_and_rotates_frames_continuously() {
        let d = Design {
            path: Path::Arc,
            ..Design::default()
        };
        let plan = d.validate().unwrap();
        assert!((plan.centreline_length_mm - 150.0 * std::f64::consts::FRAC_PI_2).abs() < 1e-10);
        let last = d.arc_plane(0, plan.centreline_length_mm);
        assert!((last.origin[0] - 150.0).abs() < 1e-10);
        assert!((last.origin[1] - 150.0).abs() < 1e-10);
        assert!(last.along[0] < -0.9999);
        let right = Design {
            bend_angle_deg: -90.0,
            ..d.clone()
        };
        let end = right.arc_plane(0, plan.centreline_length_mm);
        assert!((end.origin[1] + 150.0).abs() < 1e-10);
        assert!(
            Design {
                mode: Mode::Flat,
                ..d
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn rejects_bad_floats_and_nonmanufacturable_sections() {
        for length_mm in [f64::NAN, f64::INFINITY, -1.0, 1e20] {
            assert!(
                Design {
                    length_mm,
                    ..Design::default()
                }
                .validate()
                .is_err()
            );
        }
        assert!(
            Design {
                tooth_depth_mm: 6.0,
                width_mm: 10.0,
                ..Design::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            Design {
                bridge_thickness_mm: 2.0,
                ..Design::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            Design {
                mode: Mode::Flat,
                bed_y_mm: 55.0,
                ..Design::default()
            }
            .validate()
            .is_err()
        );
    }
}
