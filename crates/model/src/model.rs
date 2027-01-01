//! Starting a manifest into a running simulation.

use std::ops::{Deref, DerefMut};

use econlab_kernel::{
    EntityId, EntityType, Random, Schedule, Simulation, Status, Transaction, TransactionError,
    TransactionInfo, Value, ValueType, World, engine_version,
};
use serde_json::{Map, json};

use crate::error::ManifestError;
use crate::manifest::{Between, Category, EntityGroup, GroupValue, Manifest};
use crate::module::{Module, Setup};

/// A running simulation and the manifest it was started from.
pub struct Model {
    simulation: Simulation,
    manifest: Manifest,
    event_kinds: Vec<String>,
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
            if !module.repeatable
                && modules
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
        if let Some(phase) = manifest
            .phases
            .iter()
            .find(|p| p.is_empty() || p.contains('/'))
        {
            return Err(ManifestError::BadPhase(phase.clone()));
        }
        let mut world = World::with_seed(manifest.seed);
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
        check_spreads(&manifest.initial, &manifest.entity_types)?;
        check_ranges(&manifest.initial, &manifest.entity_types)?;
        create_initial(&mut world, &manifest.initial, manifest.seed)
            .map_err(ManifestError::Initial)?;
        let mut processes = vec![];
        let mut guarded = vec![];
        let mut event_kinds = vec![];
        for (module, used) in modules.into_iter().zip(&manifest.modules) {
            let mut setup = Setup {
                world: &mut world,
                seed: manifest.seed,
                module: &module.id,
                calendar: &manifest.calendar,
                phases: &manifest.phases,
                declared: &module.parameters,
                parameters: &used.parameters,
                modules: &manifest.modules,
                processes: &mut processes,
                guarded: &mut guarded,
                event_kinds: &mut event_kinds,
            };
            (module.install)(&mut setup).map_err(|reason| ManifestError::Install {
                module: module.id.clone(),
                reason: reason.to_string(),
            })?;
        }
        crate::rules::check(
            &manifest.rules,
            &manifest.entity_types,
            &manifest.phases,
            &guarded,
        )?;
        processes.extend(crate::rules::processes(
            &manifest.rules,
            &manifest.phases,
            &manifest.calendar.unit,
        ));
        let schedule = Schedule {
            calendar: manifest.calendar.clone(),
            phases: manifest.phases.clone(),
            processes,
        };
        let simulation =
            Simulation::start(world, schedule, manifest.seed).map_err(ManifestError::Schedule)?;
        // The model's own kinds: the setup transaction, declarative rules, and the kernel's expiry.
        event_kinds.extend(["setup", "rules", "expire"].map(String::from));
        event_kinds.sort();
        event_kinds.dedup();
        Ok(Model {
            simulation,
            manifest,
            event_kinds,
        })
    }

    /// The manifest this model started from, with every parameter filled in.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Every event kind the model can commit, sorted and without repeats: those its modules
    /// declare, plus `setup`, `rules` and the kernel's `expire`.
    pub fn event_kinds(&self) -> Vec<String> {
        self.event_kinds.clone()
    }

    /// The (phase, process name) of every process, in the order they run within a tick.
    pub fn processes(&self) -> Vec<(String, String)> {
        let owned = |(phase, name): (&str, &str)| (phase.to_string(), name.to_string());
        self.simulation.processes().into_iter().map(owned).collect()
    }

    /// Runs up to `days` ticks, dropping each tick's events and keeping its summary. Stops at
    /// the first step error and returns it as text; a stopped run returns it again.
    pub fn step_days(&mut self, days: u32) -> (Vec<String>, Option<String>) {
        let mut summaries = vec![];
        for _ in 0..days {
            if let Err(error) = self.simulation.step() {
                return (summaries, Some(error.to_string()));
            }
            self.simulation.take_events();
            summaries.push(self.summary());
        }
        (summaries, None)
    }

    /// The world as JSON: the tick, living counts, total stocks, and the sum and mean of every
    /// number property over living entities. A whole-number sum that overflows becomes `null`.
    pub fn summary(&self) -> String {
        let world = self.simulation.world();
        let mut living = Map::new();
        let mut properties = Map::new();
        for entity_type in world.entity_types() {
            let name = &entity_type.name;
            living.insert(name.clone(), world.living(name).count().into());
            let mut numbers = Map::new();
            for property in &entity_type.properties {
                let values: Vec<Value> = world
                    .living(name)
                    .filter_map(|id| world.property(id, &property.name).ok())
                    .filter(|value| *value != Value::Null)
                    .collect();
                let count = values.len() as f64;
                let stats = match property.value_type {
                    ValueType::Integer { .. } => {
                        // i128 cannot overflow here, so the order of the values never matters.
                        let total: i128 = values
                            .iter()
                            .map(|value| match value {
                                Value::Integer(n) => i128::from(*n),
                                _ => 0,
                            })
                            .sum();
                        let sum = i64::try_from(total).ok();
                        let mean = sum.filter(|_| count > 0.0).map(|s| s as f64 / count);
                        json!({"sum": sum, "mean": mean})
                    }
                    ValueType::Float { .. } => {
                        let sum: f64 = values
                            .iter()
                            .map(|value| if let Value::Float(f) = value { *f } else { 0.0 })
                            .sum();
                        json!({"sum": sum, "mean": (count > 0.0).then(|| sum / count)})
                    }
                    _ => continue,
                };
                numbers.insert(property.name.clone(), stats);
            }
            properties.insert(name.clone(), numbers.into());
        }
        let stocks: Map<String, serde_json::Value> = self
            .manifest
            .resources
            .iter()
            .map(|resource| {
                let held = world
                    .stock_flow(&resource.name)
                    .ok()
                    .and_then(|flow| flow.inflows.checked_sub(flow.outflows));
                (resource.name.clone(), json!(held))
            })
            .collect();
        json!({
            "tick": self.simulation.tick(),
            "living": living,
            "stocks": stocks,
            "properties": properties,
        })
        .to_string()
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
fn create_initial(
    world: &mut World,
    groups: &[EntityGroup],
    seed: u64,
) -> Result<(), TransactionError> {
    let draws = Random::new(seed, "starting-groups");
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
        for (index, group) in groups.iter().enumerate().filter(|(_, g)| g.count == 0) {
            let stream = draws.split(index as u64);
            create_entities(&mut trial, group, 1, &stream, None)?;
        }
    }
    if groups.iter().all(|group| group.count == 0) {
        return Ok(());
    }
    let mut setup = world.begin(info())?;
    let mut created = vec![];
    for (index, group) in groups.iter().enumerate() {
        let stream = draws.split(index as u64);
        create_entities(&mut setup, group, group.count, &stream, Some(&mut created))?;
    }
    setup.commit()?;
    Ok(())
}

/// Refuses a spread on a property that is not a reference, one that is empty, reaches past the entities earlier groups create, or reaches
/// any entity not of its type. Entities are numbered in creation order, group by group.
fn check_spreads(groups: &[EntityGroup], types: &[EntityType]) -> Result<(), ManifestError> {
    let mut before = 0_u64;
    for (index, group) in groups.iter().enumerate() {
        for (name, value) in &group.values {
            let GroupValue::Spread(spread) = value else {
                continue;
            };
            let refuse = |reason| ManifestError::BadSpread {
                group: index + 1,
                entity_type: group.entity_type.clone(),
                reason,
            };
            // An unknown entity type is left to the existing checks.
            if let Some(kind) = types.iter().find(|t| t.name == group.entity_type) {
                match kind.properties.iter().find(|p| p.name == *name) {
                    None => return Err(refuse("is on a property its type lacks")),
                    Some(p) if p.value_type != ValueType::Reference => {
                        return Err(refuse("is on a property that is not a reference"));
                    }
                    Some(_) => {}
                }
            }
            if spread.over == 0 {
                return Err(refuse("covers no entities"));
            }
            let end = spread
                .first
                .checked_add(spread.over)
                .filter(|end| *end <= before);
            let Some(end) = end else {
                return Err(refuse("reaches entities no earlier group creates"));
            };
            let mut start = 0_u64;
            for earlier in &groups[..index] {
                let stop = start + u64::from(earlier.count);
                if start < stop
                    && start < end
                    && stop > spread.first
                    && earlier.entity_type != spread.entity_type
                {
                    return Err(refuse("reaches entities of another type"));
                }
                start = stop;
            }
        }
        before += u64::from(group.count);
    }
    Ok(())
}

/// Refuses a `Between` with its low above its high, or on a property that is not a whole number, or past its bounds.
fn check_ranges(groups: &[EntityGroup], types: &[EntityType]) -> Result<(), ManifestError> {
    for (index, group) in groups.iter().enumerate() {
        for (name, value) in &group.values {
            let GroupValue::Between(range) = value else {
                continue;
            };
            let refuse = |reason| ManifestError::BadRange {
                group: index + 1,
                entity_type: group.entity_type.clone(),
                reason,
            };
            // An unknown type or property is left to the existing checks.
            let property = types
                .iter()
                .find(|t| t.name == group.entity_type)
                .and_then(|t| t.properties.iter().find(|p| p.name == *name));
            if range.low > range.high {
                return Err(refuse("has its low above its high"));
            }
            match property.map(|p| &p.value_type) {
                None => {}
                Some(ValueType::Integer { min, max }) => {
                    if min.is_some_and(|min| range.low < min)
                        || max.is_some_and(|max| range.high > max)
                    {
                        return Err(refuse("reaches outside the property's bounds"));
                    }
                }
                Some(_) => return Err(refuse("is on a property that is not a whole number")),
            }
        }
    }
    Ok(())
}

/// Adds `count` active, stocked entities of the group to the transaction, appending their ids to
/// `created`. Member `m` draws its ranges from `stream.split(m)`. Member `i` of a spread points at `created[first + i % over]`; `check_spreads` has
/// made sure that exists.
fn create_entities(
    setup: &mut Transaction<'_>,
    group: &EntityGroup,
    count: u32,
    stream: &Random,
    mut created: Option<&mut Vec<EntityId>>,
) -> Result<(), TransactionError> {
    let mut values: Vec<(&str, Value)> = vec![];
    for (name, value) in &group.values {
        if let GroupValue::Plain(value) = value {
            values.push((name.as_str(), value.clone()));
        }
    }
    let plain = values.len();
    for member in 0..u64::from(count) {
        values.truncate(plain);
        let mut draws = stream.split(member);
        for (name, value) in &group.values {
            if let GroupValue::Between(Between { low, high }) = value {
                // In range: `check_ranges` has refused a low above its high.
                let n = draws.between(*low, *high).expect("low is not above high");
                values.push((name.as_str(), Value::Integer(n)));
                continue;
            }
            // The trial of an empty group has no entities to point at, so it leaves spreads unset.
            let (GroupValue::Spread(spread), Some(created)) = (value, created.as_deref()) else {
                continue;
            };
            // In range: `check_spreads` has refused the rest.
            let target = created[(spread.first + member % spread.over) as usize];
            values.push((name.as_str(), Value::Reference(target)));
        }
        let entity = setup.create_entity(&group.entity_type, &values)?;
        setup.set_status(entity, Status::Active)?;
        for (resource, amount) in &group.stocks {
            setup.add(entity, resource, *amount)?;
        }
        if let Some(created) = created.as_deref_mut() {
            created.push(entity);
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
