//! Browser bindings; no engine logic.

use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn engine_version() -> String {
    econlab_kernel::engine_version().to_string()
}
