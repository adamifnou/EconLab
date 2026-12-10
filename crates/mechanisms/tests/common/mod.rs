//! Helpers shared by the test files; each file uses only some of them.
#![allow(dead_code)]

use econlab_kernel::{Change, Process, TransactionError};
use econlab_kernel::{EntityId, Event, Tick, Value};
use econlab_mechanisms::village;
use econlab_model::{Category, EntityGroup, Interface, Manifest, Module, ModuleUse};

pub type Installed = Result<(), Box<dyn std::error::Error>>;

/// One household, created active with these stocks of bread (none if 0).
pub fn household(need: i64, hours: i64, bread: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "household".to_string(),
        count: 1,
        values: [
            ("need", need),
            ("hours", hours),
            ("wanted", 0),
            ("unmet", 0),
        ]
        .map(|(name, value)| (name.to_string(), Value::Integer(value)))
        .to_vec(),
        stocks: if bread > 0 {
            vec![("bread".to_string(), bread)]
        } else {
            vec![]
        },
    }
}

/// One bakery holding `bread` (none if 0).
pub fn bakery(bread: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "bakery".to_string(),
        count: 1,
        values: vec![],
        stocks: if bread > 0 {
            vec![("bread".to_string(), bread)]
        } else {
            vec![]
        },
    }
}

/// The village with these entities instead of its own, created in this order.
pub fn village_of(groups: Vec<EntityGroup>) -> Manifest {
    Manifest {
        initial: groups,
        ..village()
    }
}

/// The village with one household per entry of `needs` (offering no labour), then the bakery
/// holding `bread`. Entities are created households first, bakery last.
pub fn village_with(needs: &[i64], bread: i64) -> Manifest {
    let mut groups: Vec<EntityGroup> = needs.iter().map(|need| household(*need, 0, 0)).collect();
    groups.push(bakery(bread));
    village_of(groups)
}

/// Three households wanting 3 each, and one loaf a day: one household's hour makes it.
pub fn one_loaf_a_day() -> Manifest {
    let mut manifest = village_with(&[3, 3, 3], 0);
    manifest.initial[2].values[1].1 = Value::Integer(1);
    set_parameter(
        &mut manifest,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut manifest, "recipe", "good_per_batch", Value::Integer(1));
    manifest
}

/// Sets (or adds) a parameter of a listed module.
pub fn set_parameter(manifest: &mut Manifest, module: &str, name: &str, value: Value) {
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == module)
        .unwrap();
    used.parameters.retain(|(known, _)| known != name);
    used.parameters.push((name.to_string(), value));
}

pub fn uses(id: &str) -> ModuleUse {
    ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: vec![],
    }
}

pub fn interface(name: &str) -> Interface {
    Interface {
        name: name.to_string(),
        version: 1,
    }
}

/// A test module with nothing declared but what the arguments say.
pub fn module(
    id: &str,
    categories: Vec<Category>,
    provides: Vec<Interface>,
    requires: Vec<Interface>,
    install: fn(&mut econlab_model::Setup<'_>) -> Installed,
) -> Module {
    Module {
        id: id.to_string(),
        version: 1,
        categories,
        provides,
        requires,
        conflicts: vec![],
        parameters: vec![],
        install,
    }
}

/// A process that runs every day.
pub fn daily(
    name: &str,
    phase: &str,
    run: impl Fn(&mut Tick<'_>) -> Installed + 'static,
) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(run),
    }
}

/// The event kinds of one tick, in order.
pub fn kinds(events: &[Event], tick: u64) -> Vec<&str> {
    events
        .iter()
        .filter(|event| event.info.tick == tick)
        .map(|event| event.info.kind.as_str())
        .collect()
}

/// Every transfer of bread or labour in the events of this kind and tick, as
/// (from, to, resource, amount), sorted.
pub fn transfers(
    events: &[Event],
    tick: u64,
    kind: &str,
) -> Vec<(EntityId, EntityId, String, i64)> {
    let mut found: Vec<_> = events
        .iter()
        .filter(|event| event.info.tick == tick && event.info.kind == kind)
        .flat_map(|event| event.changes.iter())
        .filter_map(|change| match change {
            Change::Transferred {
                from,
                to,
                resource,
                amount,
            } => Some((*from, *to, resource.clone(), *amount)),
            _ => None,
        })
        .collect();
    found.sort_by_key(|found| (found.0, found.1));
    found
}

/// Ends a transaction, treating one that changed nothing as fine.
pub fn finish(tx: econlab_kernel::Transaction<'_>) -> Installed {
    match tx.commit() {
        Ok(_) | Err(TransactionError::NothingToCommit) => Ok(()),
        Err(refused) => Err(refused.into()),
    }
}

/// The entity that has no `need`: the bakery.
pub fn bakery_id(tick: &Tick<'_>) -> EntityId {
    tick.entity_ids()
        .find(|id| tick.property(*id, "need").is_err())
        .unwrap()
}

fn install_gift(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("gift", "demographics", |tick| {
        if tick.number() == 2 {
            let bakery = bakery_id(tick);
            let mut tx = tick.begin("gift", None, &[], &[])?;
            tx.add(bakery, "bread", 10)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// A module that gives the bakery 10 loaves on day 2.
pub fn gift() -> Module {
    module("gift", vec![], vec![], vec![], install_gift)
}
