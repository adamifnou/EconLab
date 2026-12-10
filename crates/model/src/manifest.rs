//! The plain data that describes a whole simulation.

use econlab_kernel::{Calendar, EntityType, Resource, Value};
use serde::{Deserialize, Serialize};

/// Everything needed to start a simulation: which modules run, with which settings, on what
/// starting world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    /// Of this model.
    pub version: u32,
    /// Must equal `econlab_kernel::engine_version()`.
    pub engine: String,
    /// In the order they install and, within a phase, run.
    pub modules: Vec<ModuleUse>,
    /// Categories this model deliberately leaves out.
    pub absent: Vec<Category>,
    pub entity_types: Vec<EntityType>,
    pub resources: Vec<Resource>,
    pub initial: Vec<EntityGroup>,
    pub calendar: Calendar,
    pub phases: Vec<String>,
    pub seed: u64,
}

/// A catalogue module chosen by a manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleUse {
    pub id: String,
    /// The exact version wanted.
    pub version: u32,
    pub parameters: Vec<(String, Value)>,
}

/// Identical initial entities of one type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityGroup {
    pub entity_type: String,
    /// 0 creates nothing, but the group must still be valid.
    pub count: u32,
    pub values: Vec<(String, Value)>,
    /// Resource and the amount each entity holds. Non-storable stock expires as tick 0 closes.
    pub stocks: Vec<(String, i64)>,
}

/// A kind of economic mechanism a model must either use or declare absent (SRS 15.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Category {
    Behavior,
    Information,
    Demographics,
    Production,
    Allocation,
    Finance,
    Ownership,
    Institutions,
    ExternalSector,
}

impl Category {
    pub(crate) const ALL: [Category; 9] = [
        Category::Behavior,
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Allocation,
        Category::Finance,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ];
}
