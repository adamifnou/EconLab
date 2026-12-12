//! Browser bindings; no engine logic.

use econlab_model::{Manifest, Model, describe_catalogue};
use serde_json::json;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn engine_version() -> String {
    econlab_kernel::engine_version().to_string()
}

#[wasm_bindgen]
pub fn catalogue() -> String {
    describe_catalogue(&econlab_mechanisms::catalogue())
}

/// Starts the text as a model, or says whether the file or the economy was at fault.
fn start(text: &str) -> Result<Model, (&'static str, String)> {
    let manifest = Manifest::from_text(text).map_err(|e| ("file", e.to_string()))?;
    Model::start(manifest, &econlab_mechanisms::catalogue()).map_err(|e| ("economy", e.to_string()))
}

/// `{"ok":true}`, or `{"ok":false,"stage":"file"|"economy","message":...}`.
#[wasm_bindgen]
pub fn check(text: &str) -> String {
    match start(text) {
        Ok(_) => json!({"ok": true}),
        Err((stage, message)) => json!({"ok": false, "stage": stage, "message": message}),
    }
    .to_string()
}
