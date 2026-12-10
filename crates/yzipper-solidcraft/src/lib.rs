#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, _: String) -> Result<String, PluginError> {
            if entry == "describe" {
                return Ok(serde_json::json!({"version": "0.1.0", "units": "mm"}).to_string());
            }
            Err(PluginError::InvalidInput(FieldFailure {
                field: "entry".into(),
                reason: "Use describe.".into(),
            }))
        }
    }

    export!(Plugin);
}
