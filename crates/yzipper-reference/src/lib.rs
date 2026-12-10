//! Generate a straight print kit from the user-selected jiaji3DP reference 3MF.

mod format;
mod mesh;
mod source;

#[cfg(target_arch = "wasm32")]
mod plugin;

use serde::Deserialize;
use serde_json::{Value, json};

pub(crate) const PITCH_MM: f64 = 3.92;
pub(crate) const SOURCE_PERIODS: u32 = 57;
const SOURCE_LENGTH_MM: f64 = 224.179_992;
const PERIOD_RANGE: std::ops::RangeInclusive<u32> = 8..=63;
pub const MAX_SOURCE_BYTES: usize = 12 * 1024 * 1024;
pub const SOURCE_URL: &str = "https://makerworld.com/models/2658782#profileId-2940552";
pub const SOURCE_LICENSE: &str = "CC BY-NC-SA 4.0";

type Result<T> = std::result::Result<T, String>;
type Point = [f64; 3];
type Triangle = [u32; 3];

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plate {
    #[default]
    Strips,
    Slider,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub plate: Plate,
    pub periods: Option<u32>,
    pub length_mm: Option<f64>,
}

#[derive(Default)]
pub(crate) struct Mesh {
    pub points: Vec<Point>,
    pub triangles: Vec<Triangle>,
}

pub(crate) struct Part {
    pub name: String,
    pub group: Option<&'static str>,
    pub mesh: Mesh,
}

pub struct Kit {
    parts: Vec<Part>,
    options: Options,
    periods: u32,
}

impl Kit {
    pub fn generate(input: &[u8], options: Options) -> Result<Self> {
        if input.len() > MAX_SOURCE_BYTES {
            return Err("The source 3MF exceeds the 12 MiB limit.".into());
        }
        let periods = options.strip_periods()?;
        let mut parts = source::read(input, options.plate)?;
        if matches!(options.plate, Plate::Strips) {
            for (index, part) in parts.iter_mut().enumerate() {
                if periods != SOURCE_PERIODS {
                    part.mesh = mesh::repeat(&part.mesh, periods)?;
                }
                let (low, _) = part.mesh.bounds()?;
                part.mesh
                    .translate([5.0 + index as f64 * 29.0 - low[0], 5.0 - low[1], -low[2]]);
            }
        } else {
            let (low, _) = bounds(&parts)?;
            for part in &mut parts {
                part.mesh.translate([5.0 - low[0], 5.0 - low[1], -low[2]]);
            }
        }
        Ok(Self {
            parts,
            options,
            periods,
        })
    }

    pub fn solidcraft(&self) -> Result<Vec<u8>> {
        format::solidcraft(&self.parts, self.title())
    }

    pub fn print_3mf(&self) -> Result<Vec<u8>> {
        format::print_3mf(&self.parts, self.title())
    }

    pub fn report(&self) -> Result<Value> {
        let (low, high) = bounds(&self.parts)?;
        let parts: Vec<_> = self
            .parts
            .iter()
            .map(|part| {
                let (min, max) = part.mesh.bounds()?;
                Ok(json!({
                    "name": part.name, "group": part.group, "vertices": part.mesh.points.len(),
                    "triangles": part.mesh.triangles.len(), "min_mm": min, "max_mm": max
                }))
            })
            .collect::<Result<_>>()?;
        let mut report = json!({
            "name": self.title(), "author": "jiaji3DP", "source": SOURCE_URL,
            "geometry_license": SOURCE_LICENSE, "parts": parts,
            "plate_size_mm": std::array::from_fn::<_, 3, _>(|axis| high[axis] - low[axis])
        });
        if matches!(self.options.plate, Plate::Strips) {
            report["pitch_mm"] = json!(PITCH_MM);
            report["periods"] = json!(self.periods);
            report["length_mm"] = json!(high[1] - low[1]);
            if let Some(requested) = self.options.length_mm {
                report["requested_length_mm"] = json!(requested);
            }
        }
        Ok(report)
    }

    fn title(&self) -> &'static str {
        match self.options.plate {
            Plate::Strips => "Y-Zipper Original Strips",
            Plate::Slider => "Y-Zipper Original Slider",
        }
    }
}

impl Options {
    fn strip_periods(self) -> Result<u32> {
        if !matches!(self.plate, Plate::Strips)
            && (self.periods.is_some() || self.length_mm.is_some())
        {
            return Err("Length applies only to strips.".into());
        }
        let periods = match (self.length_mm, self.periods) {
            (Some(_), Some(_)) => return Err("Provide length_mm or periods.".into()),
            (Some(length), None) => {
                if !(32.1..=247.7).contains(&length) {
                    return Err("Use a strip length between 32.1 and 247.7 mm.".into());
                }
                (f64::from(SOURCE_PERIODS) + ((length - SOURCE_LENGTH_MM) / PITCH_MM).round())
                    as u32
            }
            (None, periods) => periods.unwrap_or(SOURCE_PERIODS),
        };
        if !PERIOD_RANGE.contains(&periods) {
            return Err("Use 8–63 periods for a single A1 build plate.".into());
        }
        Ok(periods)
    }
}

fn bounds(parts: &[Part]) -> Result<(Point, Point)> {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for part in parts {
        let (a, b) = part.mesh.bounds()?;
        for axis in 0..3 {
            low[axis] = low[axis].min(a[axis]);
            high[axis] = high[axis].max(b[axis]);
        }
    }
    Ok((low, high))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_lengths_keep_the_original_pitch() {
        for (length_mm, expected) in [(32.1, 8), (95.0, 24), (224.18, 57), (247.7, 63)] {
            let options = Options {
                length_mm: Some(length_mm),
                ..Options::default()
            };
            assert_eq!(options.strip_periods().unwrap(), expected);
        }
        assert_eq!(Options::default().strip_periods().unwrap(), SOURCE_PERIODS);
    }

    #[test]
    fn rejects_conflicting_lengths_and_slider_parameters() {
        assert!(
            Options {
                length_mm: Some(f64::NAN),
                ..Options::default()
            }
            .strip_periods()
            .is_err()
        );
        assert!(
            Options {
                length_mm: Some(95.0),
                periods: Some(24),
                ..Options::default()
            }
            .strip_periods()
            .is_err()
        );
        assert!(
            Options {
                plate: Plate::Slider,
                periods: Some(24),
                ..Options::default()
            }
            .strip_periods()
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires the original 3MF supplied through YZIPPER_ORIGINAL_3MF"]
    fn preserves_author_mesh_and_resizes_its_complete_periods() {
        let input = std::fs::read(std::env::var_os("YZIPPER_ORIGINAL_3MF").unwrap()).unwrap();
        for plate in [Plate::Strips, Plate::Slider] {
            let author = source::read(&input, plate).unwrap();
            let kit = Kit::generate(
                &input,
                Options {
                    plate,
                    ..Options::default()
                },
            )
            .unwrap();
            assert_eq!(author.len(), kit.parts.len());
            for (old, new) in author.iter().zip(&kit.parts) {
                assert_eq!(old.mesh.triangles, new.mesh.triangles);
                for (a, b) in old.mesh.points.iter().zip(&new.mesh.points) {
                    for axis in 0..3 {
                        let old_distance = a[axis] - old.mesh.points[0][axis];
                        let new_distance = b[axis] - new.mesh.points[0][axis];
                        assert!((old_distance - new_distance).abs() < 1.0e-8);
                    }
                }
            }
        }
        let author = source::read(&input, Plate::Strips).unwrap();
        let strip = &author[0].mesh;
        for periods in PERIOD_RANGE {
            if periods == SOURCE_PERIODS {
                continue;
            }
            let generated =
                mesh::repeat(strip, periods).unwrap_or_else(|e| panic!("{periods}: {e}"));
            let (low, high) = generated.bounds().unwrap();
            let expected =
                SOURCE_LENGTH_MM + (f64::from(periods) - f64::from(SOURCE_PERIODS)) * PITCH_MM;
            assert!((high[1] - low[1] - expected).abs() < 0.001);
            assert!((high[0] - low[0] - 23.0).abs() < 0.001);
            assert!((high[2] - low[2] - 4.5).abs() < 0.001);
        }
    }
}
