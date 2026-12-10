//! Helpers shared by the test files; each file uses only some of them.
#![allow(dead_code)]

use econlab_kernel::{Change, Process, TransactionError};
use econlab_kernel::{EntityId, Event, StockFlow, Tick, Value, World};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{
    Category, EntityGroup, Interface, Manifest, ManifestError, Model, Module, ModuleUse,
};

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
    interface_at(name, 1)
}

pub fn interface_at(name: &str, version: u32) -> Interface {
    Interface {
        name: name.to_string(),
        version,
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

fn install_nothing(_: &mut econlab_model::Setup<'_>) -> Installed {
    Ok(())
}

/// A module that provides `household_demand` at this version and does nothing.
pub fn demand_stub(version: u32) -> Module {
    module(
        "demand_stub",
        vec![Category::Behavior],
        vec![interface_at("household_demand", version)],
        vec![],
        install_nothing,
    )
}

/// A test module that provides `money` and does nothing.
pub fn money_stub() -> Module {
    module(
        "money_stub",
        vec![Category::Finance],
        vec![interface("money")],
        vec![],
        install_nothing,
    )
}

/// The village with only this module listed, its parameters as the village gives them and an
/// empty world, so that nothing else can be refused first. `administrative_allocation` comes
/// after a stub that provides `household_demand`, so that subsistence is never the refuser.
fn alone(module: &str) -> (Manifest, Vec<Module>) {
    let mut manifest = if module == "posted_prices" {
        money_village()
    } else {
        village()
    };
    let mut modules = catalogue();
    let listed: Vec<ModuleUse> = manifest
        .modules
        .iter()
        .filter(|used| used.id == module)
        .cloned()
        .collect();
    manifest.modules = listed;
    if module == "administrative_allocation" {
        manifest.modules.insert(0, uses("demand_stub"));
        modules.push(demand_stub(2));
    }
    if module == "posted_prices" {
        manifest.modules.insert(0, uses("money_stub"));
        manifest.modules.insert(0, uses("demand_stub"));
        modules.push(demand_stub(2));
        modules.push(money_stub());
    }
    let used: Vec<Category> = modules
        .iter()
        .filter(|m| manifest.modules.iter().any(|listed| listed.id == m.id))
        .flat_map(|m| m.categories.clone())
        .collect();
    manifest.absent = ALL_CATEGORIES
        .into_iter()
        .filter(|category| !used.contains(category))
        .collect();
    manifest.initial = vec![];
    (manifest, modules)
}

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

/// Starts the module alone in the village after `change`, returning why it was refused, if so.
pub fn refusal(module: &str, change: impl FnOnce(&mut Manifest)) -> Option<ManifestError> {
    let (mut manifest, modules) = alone(module);
    change(&mut manifest);
    Model::start(manifest, &modules).err()
}

/// Asserts that `module` refuses to install after `change`, with a message naming `mentions`.
pub fn assert_refused(
    module: &str,
    case: &str,
    change: impl FnOnce(&mut Manifest),
    mentions: &str,
) {
    assert_refused_because(module, case, change, mentions, "");
}

/// Like `assert_refused`, and the message also contains `cause`.
pub fn assert_refused_because(
    module: &str,
    case: &str,
    change: impl FnOnce(&mut Manifest),
    mentions: &str,
    cause: &str,
) {
    match refusal(module, change) {
        Some(ManifestError::Install {
            module: refuser,
            reason,
        }) => {
            assert_eq!(refuser, module, "{module}, {case}: {reason}");
            for word in [mentions, cause] {
                assert!(
                    reason.contains(word),
                    "{module}, {case}: {reason:?} does not mention {word:?}"
                );
            }
        }
        other => panic!("{module}, {case}: expected an install refusal, got {other:?}"),
    }
}

/// Removes a property from an entity type of the manifest.
pub fn without_property(manifest: &mut Manifest, entity_type: &str, property: &str) {
    let entity = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == entity_type)
        .unwrap();
    entity
        .properties
        .retain(|declared| declared.name != property);
}

/// Changes one property of an entity type of the manifest.
pub fn change_property(
    manifest: &mut Manifest,
    entity_type: &str,
    property: &str,
    change: impl FnOnce(&mut econlab_kernel::Property),
) {
    let entity = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == entity_type)
        .unwrap();
    let declared = entity
        .properties
        .iter_mut()
        .find(|declared| declared.name == property)
        .unwrap();
    change(declared);
}

/// Ticket 08's table for the village after `day` days: the bakery's bread, nobody's leftovers,
/// no labour held, and the running totals of labour and bread.
pub fn assert_village_day(world: &World, bakery: EntityId, households: &[EntityId], day: i64) {
    assert_eq!(world.stock(bakery, "bread"), Ok(10 * day), "day {day}");
    let mut labour_held = world.stock(bakery, "labour").unwrap();
    for id in households {
        assert_eq!(world.stock(*id, "bread"), Ok(0), "day {day}");
        assert_eq!(world.property(*id, "unmet"), Ok(Value::Integer(0)));
        labour_held += world.stock(*id, "labour").unwrap();
    }
    assert_eq!(labour_held, 0, "day {day}");
    assert_eq!(
        world.stock_flow("labour"),
        Ok(StockFlow {
            inflows: 80 * day,
            outflows: 80 * day
        }),
        "day {day}"
    );
    assert_eq!(
        world.stock_flow("bread"),
        Ok(StockFlow {
            inflows: 40 * day,
            outflows: 30 * day
        }),
        "day {day}"
    );
}
