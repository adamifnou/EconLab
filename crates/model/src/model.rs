//! Starting a manifest into a running simulation.

use std::ops::{Deref, DerefMut};

use econlab_kernel::{
    Schedule, Simulation, Status, TransactionError, TransactionInfo, Value, World, engine_version,
};

use crate::error::ManifestError;
use crate::manifest::{EntityGroup, Manifest};
use crate::module::{Module, Setup};

/// A running simulation and the manifest it was started from.
pub struct Model {
    simulation: Simulation,
    manifest: Manifest,
}

impl Model {
    /// Starts the manifest, or refuses it saying why.
    pub fn start(manifest: Manifest, catalogue: &[Module]) -> Result<Model, ManifestError> {
        if manifest.name.is_empty() {
            return Err(ManifestError::EmptyName);
        }
        if manifest.engine != engine_version() {
            return Err(ManifestError::WrongEngine {
                wanted: manifest.engine,
                running: engine_version().to_string(),
            });
        }
        let modules = manifest
            .modules
            .iter()
            .map(|used| {
                catalogue
                    .iter()
                    .find(|module| module.id == used.id)
                    .ok_or_else(|| ManifestError::UnknownModule(used.id.clone()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut world = World::new();
        for entity_type in &manifest.entity_types {
            world
                .register_type(entity_type.clone())
                .map_err(ManifestError::Registration)?;
        }
        for resource in &manifest.resources {
            world
                .register_resource(resource.clone())
                .map_err(ManifestError::Registration)?;
        }
        create_initial(&mut world, &manifest.initial).map_err(ManifestError::Initial)?;
        let mut processes = vec![];
        for module in modules {
            let mut setup = Setup {
                world: &mut world,
                seed: manifest.seed,
                module: &module.id,
                processes: &mut processes,
            };
            (module.install)(&mut setup).map_err(|reason| ManifestError::Install {
                module: module.id.clone(),
                reason: reason.to_string(),
            })?;
        }
        let schedule = Schedule {
            calendar: manifest.calendar.clone(),
            phases: manifest.phases.clone(),
            processes,
        };
        let simulation =
            Simulation::start(world, schedule, manifest.seed).map_err(ManifestError::Schedule)?;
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

/// Creates every group's entities, active and stocked, in one `"setup"` transaction at tick 0.
fn create_initial(world: &mut World, groups: &[EntityGroup]) -> Result<(), TransactionError> {
    if groups.iter().all(|group| group.count == 0) {
        return Ok(());
    }
    let mut setup = world.begin(TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    for group in groups {
        let values: Vec<(&str, Value)> = group
            .values
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect();
        for _ in 0..group.count {
            let entity = setup.create_entity(&group.entity_type, &values)?;
            setup.set_status(entity, Status::Active)?;
            for (resource, amount) in &group.stocks {
                setup.add(entity, resource, *amount)?;
            }
        }
    }
    setup.commit()?;
    Ok(())
}
