wit_bindgen::generate!({
    path: "../yzipper-solidcraft/wit",
    world: "importer-plugin",
});

use craft::plugin::{
    control, design, source,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::importer::Guest;
use serde_json::json;

use crate::{Kit, MAX_SOURCE_BYTES, Options};

struct Plugin;

impl Guest for Plugin {
    fn import_file(
        entry: String,
        file: source::FileInfo,
        options: String,
    ) -> Result<String, PluginError> {
        if entry != "generate" {
            return Err(invalid("entry", "Choose Generate from Original Y-Zipper."));
        }
        if file.size > MAX_SOURCE_BYTES as u64 || file.size == 0 {
            return Err(invalid(
                "file",
                "Choose the original MakerWorld 3MF under 12 MiB.",
            ));
        }
        let options: Options = serde_json::from_str(&options).map_err(|e| invalid("options", e))?;
        let mut bytes = Vec::with_capacity(file.size as usize);
        while (bytes.len() as u64) < file.size {
            check_cancelled()?;
            let chunk = source::read("", bytes.len() as u64, 1 << 20)?;
            if chunk.is_empty() || bytes.len() + chunk.len() > file.size as usize {
                return Err(invalid("file", "The source file changed during import."));
            }
            bytes.extend_from_slice(&chunk);
        }
        let kit = Kit::generate(&bytes, options).map_err(|e| invalid("geometry", e))?;
        let result = kit.solidcraft().map_err(|e| invalid("geometry", e))?;
        for chunk in result.chunks(1 << 20) {
            check_cancelled()?;
            design::write(chunk)?;
        }
        let report = kit.report().map_err(|e| invalid("geometry", e))?;
        Ok(json!({
            "summary": "Generated print-oriented mesh bodies from the original Y-Zipper.",
            "items": [{
                "severity": "info", "code": "source-mesh", "title": "Original mesh geometry",
                "subject": "jiaji3DP",
                "message": "Author's 3MF geometry under CC BY-NC-SA 4.0. Mesh bodies retain the source detail."
            }],
            "details": report
        }).to_string())
    }
}

fn check_cancelled() -> Result<(), PluginError> {
    if control::cancelled() {
        Err(PluginError::Cancelled)
    } else {
        Ok(())
    }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
