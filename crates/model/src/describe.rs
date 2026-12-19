//! An ODD+D description of a model (Grimm et al. 2020; Müller et al. 2013), in Markdown.

use crate::{Manifest, Model, Module};

/// Writes one section's body from the manifest.
type Body = fn(&Manifest) -> String;

/// The sections in order.
const SECTIONS: [(&str, Body); 7] = [
    ("1. Purpose and patterns", purpose),
    ("2. Entities, state variables and scales", nothing),
    ("3. Process overview and scheduling", nothing),
    ("4. Design concepts", nothing),
    ("5. Initialization", nothing),
    ("6. Input data", nothing),
    ("7. Submodels", nothing),
];

/// The model's ODD+D description. The same model and catalogue always give the same text.
pub fn describe_model(model: &Model, _catalogue: &[Module]) -> String {
    let manifest = model.manifest();
    let mut text = format!("# {} v{}\n", manifest.name, manifest.version);
    for (heading, body) in SECTIONS {
        text.push_str(&format!("\n## {heading}\n\n{}\n", body(manifest)));
    }
    text
}

fn purpose(manifest: &Manifest) -> String {
    manifest
        .purpose
        .clone()
        .unwrap_or_else(|| "Not stated in the manifest.".to_string())
}

/// Filled in by later behaviours.
fn nothing(_: &Manifest) -> String {
    String::new()
}
