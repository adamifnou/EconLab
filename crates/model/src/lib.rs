//! Model Manifests and the modules they choose: SRS 3.1's Layer 2.

mod error;
mod manifest;
mod model;
mod module;

pub use error::ManifestError;
pub use manifest::{Category, EntityGroup, Manifest, ModuleUse};
pub use model::Model;
pub use module::{Interface, Module, Parameter, Setup};
