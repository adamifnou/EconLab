//! Model Manifests and the modules they choose: SRS 3.1's Layer 2.

mod checkpoint;
mod describe;
mod error;
mod manifest;
mod manifest_file;
mod model;
mod module;
mod rules;

pub use checkpoint::ParameterChange;
pub use describe::describe_model;
pub use error::{LoadError, ManifestError};
pub use manifest::{Between, Category, EntityGroup, GroupValue, Manifest, ModuleUse, Spread};
pub use manifest_file::ManifestFileError;
pub use model::{Model, standard_phases};
pub use module::{Concept, Description, Interface, Module, Parameter, Setup, describe_catalogue};
pub use rules::{Action, Change, Compare, Condition, Rule};
