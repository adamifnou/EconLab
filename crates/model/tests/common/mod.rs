//! Helpers shared by the test files; each file uses only some of them.
#![allow(dead_code)]

use econlab_kernel::{Calendar, Period, Process, Tick, engine_version};
use econlab_model::{Category, Manifest, Module, ModuleUse, Setup};

pub type Installed = Result<(), Box<dyn std::error::Error>>;

pub const ALL_CATEGORIES: [Category; 9] = [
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

/// A manifest with no modules, every category absent and nothing else in it.
pub fn bare_manifest() -> Manifest {
    Manifest {
        name: "bare".to_string(),
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![],
        absent: ALL_CATEGORIES.to_vec(),
        entity_types: vec![],
        resources: vec![],
        initial: vec![],
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![Period {
                name: "week".to_string(),
                ticks: 7,
            }],
        },
        phases: ["first", "second"].map(String::from).to_vec(),
        seed: 42,
        rules: vec![],
        purpose: None,
    }
}

/// A module with nothing declared but its id and install.
pub fn module(id: &str, install: fn(&mut Setup<'_>) -> Installed) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        id: id.to_string(),
        version: 1,
        categories: vec![],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![],
        install,
    }
}

pub fn uses(id: &str) -> ModuleUse {
    ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: vec![],
    }
}

/// A process that does what `run` says, from `offset` in every `every`.
pub fn process(
    name: &str,
    phase: &str,
    every: &str,
    offset: u64,
    run: impl Fn(&mut Tick<'_>) -> Installed + 'static,
) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: every.to_string(),
        offset,
        run: Box::new(run),
    }
}
