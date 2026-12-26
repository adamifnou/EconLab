//! Whole models built from invented modules: grain grows on farms, and is eaten weekly.

use econlab_kernel::{
    EntityType, Event, Resource, ResourceNature, StockFlow, Tick, Value, ValueType,
};
use econlab_model::{
    Category, EntityGroup, Interface, Manifest, Model, Module, ModuleUse, Parameter, Setup,
    standard_phases,
};

mod common;
use common::{ALL_CATEGORIES, Installed, bare_manifest, module, process};

fn grain_supply() -> Interface {
    Interface {
        name: "grain_supply".to_string(),
        version: 1,
    }
}

/// Adds `amount(entity)` grain to every entity, in one transaction.
fn grow_by(
    tick: &mut Tick<'_>,
    amount: impl Fn(&Tick<'_>, econlab_kernel::EntityId) -> i64,
) -> Installed {
    let ids: Vec<_> = tick.entity_ids().collect();
    let amounts: Vec<i64> = ids.iter().map(|id| amount(tick, *id)).collect();
    let mut tx = tick.begin("grow", None, &[], &[])?;
    for (id, amount) in ids.into_iter().zip(amounts) {
        tx.add(id, "grain", amount)?;
    }
    tx.commit()?;
    Ok(())
}

// Provides grain_supply: adds `rate` grain to every entity each day.
fn install_grower(setup: &mut Setup<'_>) -> Installed {
    let Some(Value::Integer(rate)) = setup.parameter("rate").cloned() else {
        return Err("rate".into());
    };
    setup.add_process(process("grow", "production", "day", 0, move |tick| {
        grow_by(tick, |_, _| rate)
    }));
    Ok(())
}

// Provides grain_supply too, but adds 4 a day and has no parameters.
fn install_fertile(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process("grow", "production", "day", 0, |tick| {
        grow_by(tick, |_, _| 4)
    }));
    Ok(())
}

// Requires grain_supply: every week each entity eats 5 grain.
fn install_eater(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process("eat", "settlement", "week", 0, |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("eat", None, &[], &[])?;
        for id in ids {
            tx.remove(id, "grain", 5)?;
        }
        tx.commit()?;
        Ok(())
    }));
    Ok(())
}

// Random: one setup draw for a gift to the first farm, and a draw per farm per day.
fn install_weather(setup: &mut Setup<'_>) -> Installed {
    let gift = setup.random("start").between(1, 6)?;
    let first = setup.world().entity_ids().next().unwrap();
    let mut tx = setup.world().begin(econlab_kernel::TransactionInfo {
        kind: "gift".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    tx.add(first, "grain", gift)?;
    tx.commit()?;
    setup.add_process(process("rain", "production", "day", 0, |tick| {
        let random = tick.random("rain");
        grow_by(tick, move |_, id| {
            random.for_entity(id).between(1, 5).unwrap()
        })
    }));
    Ok(())
}

fn catalogue() -> Vec<Module> {
    let grower = Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::Production],
        provides: vec![grain_supply()],
        parameters: vec![Parameter {
            name: "rate".to_string(),
            value_type: ValueType::Integer {
                min: Some(1),
                max: None,
            },
            default: Some(Value::Integer(2)),
            unit: Some("kg".to_string()),
            per_agent: false,
        }],
        ..module("grower", install_grower)
    };
    let fertile = Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::Production],
        provides: vec![grain_supply()],
        ..module("fertile", install_fertile)
    };
    let eater = Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::Behavior],
        requires: vec![grain_supply()],
        ..module("eater", install_eater)
    };
    let weather = Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::ExternalSector],
        ..module("weather", install_weather)
    };
    vec![eater, weather, fertile, grower]
}

fn using(id: &str, parameters: &[(&str, Value)]) -> ModuleUse {
    ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: parameters
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
    }
}

fn manifest(modules: Vec<ModuleUse>, seed: u64) -> Manifest {
    // Every category is absent unless a listed module uses it.
    let used: Vec<Category> = catalogue()
        .iter()
        .filter(|module| modules.iter().any(|listed| listed.id == module.id))
        .flat_map(|module| module.categories.clone())
        .collect();
    let absent = ALL_CATEGORIES
        .into_iter()
        .filter(|category| !used.contains(category))
        .collect();
    Manifest {
        absent,
        modules,
        entity_types: vec![EntityType {
            name: "Farm".to_string(),
            version: 1,
            properties: vec![],
        }],
        resources: vec![Resource {
            name: "grain".to_string(),
            unit: "kg".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        }],
        initial: vec![EntityGroup {
            entity_type: "Farm".to_string(),
            count: 3,
            values: vec![],
            stocks: vec![("grain".to_string(), 10)],
        }],
        phases: standard_phases(),
        seed,
        ..bare_manifest()
    }
}

/// The grain of each farm after ticks 6, 7, 14 and 20.
fn grain_at_checkpoints(manifest: Manifest) -> Vec<Vec<i64>> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let mut seen = vec![];
    for tick in 1..=20 {
        assert_eq!(model.step(), Ok(tick));
        if [6, 7, 14, 20].contains(&tick) {
            let ids: Vec<_> = model.world().entity_ids().collect();
            seen.push(
                ids.iter()
                    .map(|id| model.world().stock(*id, "grain").unwrap())
                    .collect(),
            );
        }
    }
    seen
}

#[test]
fn two_modules_run_and_their_processes_act_on_the_farms_at_the_right_ticks() {
    // Grain per farm is 10 + 3t, less 5 for each weekly meal (ticks 7 and 14) so far.
    let manifest = manifest(
        vec![
            using("grower", &[("rate", Value::Integer(3))]),
            using("eater", &[]),
        ],
        1,
    );
    assert_eq!(
        grain_at_checkpoints(manifest),
        [[28; 3], [26; 3], [42; 3], [60; 3]]
    );
}

#[test]
fn replacing_a_module_by_another_with_the_same_interface_changes_only_the_manifest() {
    // 10 + 4t, less 5 for each weekly meal.
    let manifest = manifest(vec![using("fertile", &[]), using("eater", &[])], 1);
    assert_eq!(
        grain_at_checkpoints(manifest),
        [[34; 3], [33; 3], [56; 3], [80; 3]]
    );
}

type Outcome = (Vec<i64>, StockFlow, Vec<Event>);

fn outcome(manifest: Manifest) -> (Outcome, Manifest) {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
    }
    let stocks = model
        .world()
        .entity_ids()
        .map(|id| model.world().stock(id, "grain").unwrap())
        .collect();
    let flow = model.world().stock_flow("grain").unwrap();
    let again = model.manifest().clone();
    ((stocks, flow, model.take_events()), again)
}

#[test]
fn starting_from_the_returned_manifest_repeats_the_run_exactly_and_the_seed_matters() {
    // Uses the default rate, a setup draw and a draw per farm per tick.
    let given = manifest(
        vec![
            using("grower", &[]),
            using("eater", &[]),
            using("weather", &[]),
        ],
        7,
    );
    let (first, returned) = outcome(given.clone());
    let (second, _) = outcome(returned);
    assert_eq!(first, second);

    let (other, _) = outcome(Manifest { seed: 8, ..given });
    assert_ne!(first.0, other.0);
    assert_ne!(first.2, other.2);
}
