//! Starting a manifest into a running simulation.

use std::ops::{Deref, DerefMut};

use econlab_kernel::{Schedule, Simulation, World, engine_version};

use crate::error::ManifestError;
use crate::manifest::Manifest;
use crate::module::Module;

/// A running simulation and the manifest it was started from.
pub struct Model {
    simulation: Simulation,
    manifest: Manifest,
}

impl Model {
    /// Starts the manifest, or refuses it saying why.
    pub fn start(manifest: Manifest, _catalogue: &[Module]) -> Result<Model, ManifestError> {
        if manifest.name.is_empty() {
            return Err(ManifestError::EmptyName);
        }
        if manifest.engine != engine_version() {
            return Err(ManifestError::WrongEngine {
                wanted: manifest.engine,
                running: engine_version().to_string(),
            });
        }
        let schedule = Schedule {
            calendar: manifest.calendar.clone(),
            phases: manifest.phases.clone(),
            processes: vec![],
        };
        let simulation = Simulation::start(World::new(), schedule, manifest.seed)
            .map_err(ManifestError::Schedule)?;
        Ok(Model {
            simulation,
            manifest,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}

impl Deref for Model {
    type Target = Simulation;

    fn deref(&self) -> &Simulation {
        &self.simulation
    }
}

impl DerefMut for Model {
    fn deref_mut(&mut self) -> &mut Simulation {
        &mut self.simulation
    }
}
