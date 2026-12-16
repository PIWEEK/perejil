use wasm_bindgen::prelude::*;

/// Transpiles Perejil source into Mermaid syntax.
#[wasm_bindgen]
pub fn run(source: &str) -> Result<String, JsError> {
    crate::transpile(source).map_err(|e| JsError::new(&format!("{e:#}")))
}
