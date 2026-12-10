use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use crate::{Mesh, Part, Plate, Point, Result};

const MAX_XML: u64 = 8 * 1024 * 1024;
const IDENTITY: [f64; 12] = [1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.];

#[derive(Default)]
struct Object {
    mesh: Mesh,
    components: Vec<Component>,
}

struct Component {
    path: String,
    id: u32,
    transform: [f64; 12],
}

#[derive(Default)]
struct Model {
    objects: BTreeMap<u32, Object>,
    placements: BTreeMap<u32, [f64; 12]>,
}

pub fn read(bytes: &[u8], plate: Plate) -> Result<Vec<Part>> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Open source 3MF: {e}"))?;
    let names = model_names(&entry(&mut archive, "Metadata/model_settings.config")?)?;
    let root = read_model(&entry(&mut archive, "3D/3dmodel.model")?)?;
    let wanted = match plate {
        Plate::Strips => &["Object_1", "Object_2", "Object_3"][..],
        Plate::Slider => &["slider-28mm-1", "slider-28mm-2"][..],
    };
    let mut parts = Vec::new();
    for (object_index, name) in wanted.iter().enumerate() {
        let id = names.get(*name).ok_or_else(|| {
            format!("Missing {name}. Choose jiaji3DP's original MakerWorld 3MF profile 2940552.")
        })?;
        let object = root.objects.get(id).ok_or("Missing source object.")?;
        let placement = root.placements.get(id).ok_or("Missing source placement.")?;
        let is_strip = matches!(plate, Plate::Strips);
        if is_strip && object.components.len() != 1 || !is_strip && object.components.len() != 5 {
            return Err("Unexpected source component count.".into());
        }
        let first = object.components.first().ok_or("Empty source object.")?;
        if object.components.iter().any(|part| part.path != first.path) {
            return Err("The original source parts must share one model entry.".into());
        }
        let mut child = read_model(&entry(&mut archive, &first.path)?)?;
        for (index, reference) in object.components.iter().enumerate() {
            let mut mesh = child
                .objects
                .remove(&reference.id)
                .ok_or("Missing source mesh.")?
                .mesh;
            mesh.validate_indices()?;
            let (name, group) = if is_strip {
                let (low, high) = mesh.bounds()?;
                let expected = [23.0, 224.180004, 4.5];
                if (0..3).any(|axis| ((high[axis] - low[axis]) - expected[axis]).abs() > 0.002)
                    || reference.transform != IDENTITY
                {
                    return Err(
                        "The source strip does not match the original 23 mm profile.".into(),
                    );
                }
                (format!("Strip {}", ["A", "B", "C"][object_index]), None)
            } else {
                for point in &mut mesh.points {
                    *point = transform(transform(*point, &reference.transform), placement);
                }
                let group = ["Separator", "Converger"][object_index];
                let names = if object_index == 0 {
                    ["plate", "lock 1", "lock 2", "lock 3", "guide"]
                } else {
                    ["plate", "guide", "lock 1", "lock 2", "lock 3"]
                };
                (format!("{group} {}", names[index]), Some(group))
            };
            parts.push(Part { name, group, mesh });
        }
    }
    Ok(parts)
}

fn entry(archive: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<Vec<u8>> {
    let file = archive
        .by_name(path)
        .map_err(|e| format!("Read source entry {path}: {e}"))?;
    if file.size() > MAX_XML {
        return Err(format!("Source XML exceeds the size limit: {path}"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_XML + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_XML {
        return Err(format!("Source XML exceeds the size limit: {path}"));
    }
    Ok(bytes)
}

fn model_names(bytes: &[u8]) -> Result<BTreeMap<String, u32>> {
    let mut reader = Reader::from_reader(bytes);
    let mut names = BTreeMap::new();
    let mut object = None;
    let mut in_part = false;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(tag) if tag.name().as_ref() == b"object" => {
                object = Some(number(&tag, b"id")?);
            }
            Event::Start(tag) if tag.name().as_ref() == b"part" => in_part = true,
            Event::End(tag) if tag.name().as_ref() == b"part" => in_part = false,
            Event::End(tag) if tag.name().as_ref() == b"object" => object = None,
            Event::Empty(tag) if tag.name().as_ref() == b"metadata" && !in_part => {
                if let Some(id) = object
                    && attribute(&tag, b"key")?.as_deref() == Some("name")
                    && let Some(name) = attribute(&tag, b"value")?
                {
                    names.insert(name, id);
                }
            }
            Event::Eof => return Ok(names),
            _ => {}
        }
    }
}

fn read_model(bytes: &[u8]) -> Result<Model> {
    let mut reader = Reader::from_reader(bytes);
    let mut model = Model::default();
    let mut current: Option<u32> = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(tag) | Event::Empty(tag) => match tag.local_name().as_ref() {
                b"model" if attribute(&tag, b"unit")?.as_deref() != Some("millimeter") => {
                    return Err("The reference must use millimetres.".into());
                }
                b"object" => {
                    let id = number(&tag, b"id")?;
                    current = Some(id);
                    if model.objects.insert(id, Object::default()).is_some() {
                        return Err("Duplicate object in the source 3MF.".into());
                    }
                }
                b"component" => {
                    let path = required(&tag, b"path")?;
                    if !path.starts_with("/3D/Objects/") || path.contains("..") {
                        return Err("Unexpected source 3MF component path.".into());
                    }
                    model
                        .objects
                        .get_mut(&current.ok_or("Component outside object.")?)
                        .ok_or("Missing source parent object.")?
                        .components
                        .push(Component {
                            path: path.trim_start_matches('/').to_owned(),
                            id: number(&tag, b"objectid")?,
                            transform: matrix(&tag)?,
                        });
                }
                b"vertex" => {
                    let point: Point = [
                        number(&tag, b"x")?,
                        number(&tag, b"y")?,
                        number(&tag, b"z")?,
                    ];
                    if point
                        .into_iter()
                        .any(|v| !v.is_finite() || v.abs() > 10_000.0)
                    {
                        return Err("Invalid source vertex coordinate.".into());
                    }
                    model
                        .objects
                        .get_mut(&current.ok_or("Vertex outside object.")?)
                        .ok_or("Missing source object.")?
                        .mesh
                        .points
                        .push(point);
                }
                b"triangle" => {
                    let triangle = [
                        number(&tag, b"v1")?,
                        number(&tag, b"v2")?,
                        number(&tag, b"v3")?,
                    ];
                    model
                        .objects
                        .get_mut(&current.ok_or("Triangle outside object.")?)
                        .ok_or("Missing source object.")?
                        .mesh
                        .triangles
                        .push(triangle);
                }
                b"item" => {
                    model
                        .placements
                        .insert(number(&tag, b"objectid")?, matrix(&tag)?);
                }
                _ => {}
            },
            Event::End(tag) if tag.local_name().as_ref() == b"object" => current = None,
            Event::Eof => return Ok(model),
            _ => {}
        }
    }
}

fn attribute(tag: &BytesStart<'_>, key: &[u8]) -> Result<Option<String>> {
    for attr in tag.attributes().with_checks(false) {
        let attr = attr.map_err(|e| e.to_string())?;
        if attr.key.local_name().as_ref() == key {
            return attr
                .unescape_value()
                .map(|v| Some(v.into_owned()))
                .map_err(|e| e.to_string());
        }
    }
    Ok(None)
}

fn required(tag: &BytesStart<'_>, key: &[u8]) -> Result<String> {
    attribute(tag, key)?
        .ok_or_else(|| format!("Missing 3MF attribute {}.", String::from_utf8_lossy(key)))
}

fn number<T: std::str::FromStr>(tag: &BytesStart<'_>, key: &[u8]) -> Result<T> {
    required(tag, key)?
        .parse()
        .map_err(|_| format!("Invalid 3MF number {}.", String::from_utf8_lossy(key)))
}

fn matrix(tag: &BytesStart<'_>) -> Result<[f64; 12]> {
    let Some(value) = attribute(tag, b"transform")? else {
        return Ok(IDENTITY);
    };
    let mut fields = value.split_whitespace();
    let mut matrix = IDENTITY;
    for n in &mut matrix {
        *n = fields
            .next()
            .ok_or("Incomplete 3MF transform.")?
            .parse::<f64>()
            .map_err(|_| "Invalid 3MF transform.")?;
        if !n.is_finite() || n.abs() > 10_000.0 {
            return Err("Invalid 3MF transform.".into());
        }
    }
    if fields.next().is_some() {
        return Err("Invalid 3MF transform length.".into());
    }
    Ok(matrix)
}

fn transform([x, y, z]: Point, m: &[f64; 12]) -> Point {
    std::array::from_fn(|i| m[9 + i] + x * m[i] + y * m[3 + i] + z * m[6 + i])
}
