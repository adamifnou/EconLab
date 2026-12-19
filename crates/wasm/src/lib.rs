//! Browser bindings; no engine logic.

use econlab_model::{Manifest, Model, describe_catalogue, describe_model};
use serde_json::json;
use wasm_bindgen::prelude::{JsError, wasm_bindgen};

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

fn refusal(stage: &str, message: &str) -> String {
    json!({"ok": false, "stage": stage, "message": message}).to_string()
}

/// `{"ok":true}`, or `{"ok":false,"stage":"file"|"economy","message":...}`.
#[wasm_bindgen]
pub fn check(text: &str) -> String {
    match start(text) {
        Ok(_) => json!({"ok": true}).to_string(),
        Err((stage, message)) => refusal(stage, &message),
    }
}

/// The ODD+D description of the model, or an empty text if the text cannot start (`check` says why).
#[wasm_bindgen]
pub fn describe(text: &str) -> String {
    match start(text) {
        Ok(model) => describe_model(&model, &econlab_mechanisms::catalogue()),
        Err(_) => String::new(),
    }
}

/// The manifest text in its canonical shape, or the file-stage refusal `check` gives.
#[wasm_bindgen]
pub fn tidy(text: &str) -> String {
    match Manifest::from_text(text) {
        Ok(manifest) => manifest.to_text(),
        Err(error) => refusal("file", &error.to_string()),
    }
}

/// A started model that steps on request.
#[wasm_bindgen]
pub struct Run {
    model: Model,
    error: Option<String>,
}

#[wasm_bindgen]
impl Run {
    /// Throws the `check` refusal, as JSON text, if the text cannot start.
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<Run, JsError> {
        match start(text) {
            Ok(model) => Ok(Run { model, error: None }),
            Err((stage, message)) => Err(JsError::new(&refusal(stage, &message))),
        }
    }

    /// Runs up to `days` ticks; a JSON list with one summary per tick run. A step error stops
    /// the run for good and is kept in `error()`.
    pub fn step(&mut self, days: u32) -> String {
        let (summaries, error) = self.model.step_days(days);
        self.error = error;
        format!("[{}]", summaries.join(","))
    }

    /// A number, not a `u64`, which would reach JavaScript as a BigInt.
    pub fn tick(&self) -> f64 {
        self.model.tick() as f64
    }

    pub fn error(&self) -> Option<String> {
        self.error.clone()
    }
}
