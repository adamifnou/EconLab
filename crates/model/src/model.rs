//! Starting a manifest into a running simulation.

use std::ops::{Deref, DerefMut};

use econlab_kernel::{
    Schedule, Simulation, Status, Transaction, TransactionError, TransactionInfo, Value, World,
    engine_version,
};

use crate::error::ManifestError;
use crate::manifest::{Category, EntityGroup, Manifest};
use crate::module::{Module, Setup};

/// A running simulation and the manifest it was started from.
pub struct Model {
    simulation: Simulation,
    manifest: Manifest,
}

impl Model {
    /// Starts the manifest, or refuses it saying why.
    pub fn start(mut manifest: Manifest, catalogue: &[Module]) -> Result<Model, ManifestError> {
        if manifest.name.is_empty() {
            return Err(ManifestError::EmptyName);
        }
        if manifest.engine != engine_version() {
            return Err(ManifestError::WrongEngine {
                wanted: manifest.engine,
                running: engine_version().to_string(),
            });
        }
        let mut modules = vec![];
        let mut provided = vec![];
        for used in &mut manifest.modules {
            let module = catalogue
                .iter()
                .find(|module| module.id == used.id)
                .ok_or_else(|| ManifestError::UnknownModule(used.id.clone()))?;
            if module.version != used.version {
                return Err(ManifestError::WrongModuleVersion {
                    module: module.id.clone(),
                    wanted: used.version,
                    available: module.version,
                });
            }
            if modules
                .iter()
                .any(|earlier: &&Module| earlier.id == module.id)
            {
                return Err(ManifestError::DuplicateModule(module.id.clone()));
            }
            module.check_requires(&provided)?;
            used.parameters = module.resolve(used)?;
            provided.extend(module.provides.iter().cloned());
            modules.push(module);
        }
        check_conflicts(&modules)?;
        check_categories(&modules, &manifest.absent)?;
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
        for (module, used) in modules.into_iter().zip(&manifest.modules) {
            let mut setup = Setup {
                world: &mut world,
                seed: manifest.seed,
                module: &module.id,
                calendar: &manifest.calendar,
                parameters: &used.parameters,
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

    /// The manifest this model started from, with every parameter filled in.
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
/// An empty group creates nothing but is checked as if it had one entity.
fn create_initial(world: &mut World, groups: &[EntityGroup]) -> Result<(), TransactionError> {
    let info = || TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    if groups.iter().any(|group| group.count == 0) {
        // Dropped without commit, so the trial entities and their event vanish.
        let mut trial = world.begin(info())?;
        for group in groups.iter().filter(|group| group.count == 0) {
            create_entities(&mut trial, group, 1)?;
        }
    }
    if groups.iter().all(|group| group.count == 0) {
        return Ok(());
    }
    let mut setup = world.begin(info())?;
    for group in groups {
        create_entities(&mut setup, group, group.count)?;
    }
    setup.commit()?;
    Ok(())
}

/// Adds `count` active, stocked entities of the group to the transaction.
fn create_entities(
    setup: &mut Transaction<'_>,
    group: &EntityGroup,
    count: u32,
) -> Result<(), TransactionError> {
    let values: Vec<(&str, Value)> = group
        .values
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect();
    for _ in 0..count {
        let entity = setup.create_entity(&group.entity_type, &values)?;
        setup.set_status(entity, Status::Active)?;
        for (resource, amount) in &group.stocks {
            setup.add(entity, resource, *amount)?;
        }
    }
    Ok(())
}

/// Refuses the first pair of listed modules where either declares a conflict with the other.
fn check_conflicts(modules: &[&Module]) -> Result<(), ManifestError> {
    for (index, earlier) in modules.iter().enumerate() {
        for later in &modules[index + 1..] {
            if earlier.conflicts.contains(&later.id) || later.conflicts.contains(&earlier.id) {
                return Err(ManifestError::Conflict {
                    module: earlier.id.clone(),
                    with: later.id.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Every category must be used by a listed module or declared absent, and not both.
fn check_categories(modules: &[&Module], absent: &[Category]) -> Result<(), ManifestError> {
    for category in Category::ALL {
        let user = modules.iter().find(|m| m.categories.contains(&category));
        match (user, absent.contains(&category)) {
            (None, false) => return Err(ManifestError::UndeclaredCategory(category)),
            (Some(module), true) => {
                return Err(ManifestError::UsedCategory {
                    category,
                    module: module.id.clone(),
                });
            }
            _ => {}
        }
    }
    Ok(())
}

/// The phases of one tick, steps 2 to 9 of SRS 12.2. A manifest may use them or its own.
pub fn standard_phases() -> Vec<String> {
    [
        "demographics",
        "policy",
        "information",
        "planning",
        "production",
        "allocation",
        "settlement",
        "insolvency",
    ]
    .map(String::from)
    .to_vec()
}
