use std::fmt::Write as _;
use std::io::{Cursor, Write};

use serde_json::json;
use sha2::{Digest, Sha256};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::{Part, Result, SOURCE_LICENSE, SOURCE_URL};

type Archive = ZipWriter<Cursor<Vec<u8>>>;

pub fn solidcraft(parts: &[Part], title: &str) -> Result<Vec<u8>> {
    // SolidCraft 0.58 uses solidcraft/81 and SCMESH01 for a mesh_import feature.
    // Write the cache-free container the host uses for its own inserted meshes.
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let mut components = Vec::new();
    let mut occurrences = Vec::new();
    let mut features = Vec::new();
    let mut next_id = 1;
    for parts in parts.chunk_by(|a, b| a.group == b.group) {
        let component = if let Some(group) = parts[0].group {
            let id = next_id;
            components.push(json!({"id": id, "name": group, "parent": 0, "identification_color_index": components.len()}));
            occurrences.push(json!({
                "id": id + 1, "component": id, "parent": 0, "name": group, "grounded": true,
                "transform": [[1,0,0,0], [0,1,0,0], [0,0,1,0], [0,0,0,1]]
            }));
            next_id += 2;
            id
        } else {
            0
        };
        let mut meshes = Vec::with_capacity(parts.len());
        for part in parts {
            let mesh = &part.mesh;
            let mut bytes =
                Vec::with_capacity(24 + mesh.points.len() * 24 + mesh.triangles.len() * 12);
            bytes.extend_from_slice(b"SCMESH01");
            bytes.extend_from_slice(&(mesh.points.len() as u64 * 3).to_le_bytes());
            bytes.extend_from_slice(&(mesh.triangles.len() as u64 * 3).to_le_bytes());
            for coordinate in mesh.points.iter().flatten() {
                bytes.extend_from_slice(&coordinate.to_le_bytes());
            }
            for index in mesh.triangles.iter().flatten() {
                bytes.extend_from_slice(&index.to_le_bytes());
            }
            let path = format!("blobs/{:x}.mesh", Sha256::digest(&bytes));
            add(&mut archive, &path, &bytes, zip::CompressionMethod::Stored)?;
            meshes.push(
                json!({"name": part.name, "mesh_blob": path, "positions": [], "triangles": []}),
            );
        }
        let names: Vec<_> = parts.iter().map(|p| &p.name).collect();
        features.push(json!({
            "id": next_id, "type": "mesh_import", "inserted": true, "component": component,
            "file": "Y-Zipper by jiaji3DP (CC BY-NC-SA 4.0)", "name": parts[0].group.unwrap_or(title),
            "suppressed": false, "body_names": names, "meshes": meshes
        }));
        next_id += 1;
    }
    let document = json!({
        "format": "solidcraft/81", "name": title, "units": "mm", "next_id": next_id,
        "params": [], "next_component_color_index": components.len(),
        "components": components, "occurrences": occurrences, "features": features
    });
    add(
        &mut archive,
        "document.json",
        document.to_string().as_bytes(),
        zip::CompressionMethod::Stored,
    )?;
    add(
        &mut archive,
        "container.json",
        br#"{"format":"solidcraft-container/1"}"#,
        zip::CompressionMethod::Stored,
    )?;
    finish(archive)
}

pub fn print_3mf(parts: &[Part], title: &str) -> Result<Vec<u8>> {
    let mut model = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#,
    );
    write!(model, r#"<metadata name="Title">{title}</metadata><metadata name="Designer">jiaji3DP</metadata><metadata name="License">{SOURCE_LICENSE}</metadata><metadata name="Description">Source: {SOURCE_URL}. Prepared with Y-Zipper Original for SolidCraft.</metadata><resources>"#).unwrap();
    for (index, part) in parts.iter().enumerate() {
        write!(
            model,
            r#"<object id="{}" name="{}" type="model"><mesh><vertices>"#,
            index + 1,
            part.name
        )
        .unwrap();
        for [x, y, z] in &part.mesh.points {
            write!(model, r#"<vertex x="{x:.8}" y="{y:.8}" z="{z:.8}"/>"#).unwrap();
        }
        model.push_str("</vertices><triangles>");
        for [v1, v2, v3] in &part.mesh.triangles {
            write!(model, r#"<triangle v1="{v1}" v2="{v2}" v3="{v3}"/>"#).unwrap();
        }
        model.push_str("</triangles></mesh></object>");
    }
    let mut build = Vec::new();
    let mut next_part = 1;
    for group in parts.chunk_by(|a, b| a.group == b.group) {
        let ids = next_part..next_part + group.len();
        next_part = ids.end;
        if let Some(name) = group[0].group {
            let id = parts.len() + 1 + build.len();
            build.push(id);
            write!(
                model,
                r#"<object id="{id}" name="{name}" type="model"><components>"#
            )
            .unwrap();
            for index in ids {
                write!(model, r#"<component objectid="{index}"/>"#).unwrap();
            }
            model.push_str("</components></object>");
        } else {
            build.extend(ids);
        }
    }
    model.push_str("</resources><build>");
    for id in build {
        write!(model, r#"<item objectid="{id}"/>"#).unwrap();
    }
    model.push_str("</build></model>");

    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = zip::CompressionMethod::Stored;
    add(&mut archive, "[Content_Types].xml", br#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>"#, stored)?;
    add(&mut archive, "_rels/.rels", br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rel1" Target="/3D/3dmodel.model" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>"#, stored)?;
    add(
        &mut archive,
        "3D/3dmodel.model",
        model.as_bytes(),
        zip::CompressionMethod::Deflated,
    )?;
    finish(archive)
}

fn add(
    archive: &mut Archive,
    name: &str,
    bytes: &[u8],
    method: zip::CompressionMethod,
) -> Result<()> {
    archive
        .start_file(
            name,
            SimpleFileOptions::default().compression_method(method),
        )
        .map_err(|e| e.to_string())?;
    archive.write_all(bytes).map_err(|e| e.to_string())
}

fn finish(archive: Archive) -> Result<Vec<u8>> {
    archive
        .finish()
        .map(|writer| writer.into_inner())
        .map_err(|e| e.to_string())
}
