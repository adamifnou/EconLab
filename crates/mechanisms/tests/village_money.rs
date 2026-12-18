//! The village with money: the guard holds over a year, and only the module is the guard.

use econlab_kernel::{EntityId, Event, Property, StepError, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, Manifest, Model, ModuleUse};

mod common;
use common::{daily, module, uses};

fn money_property() -> Property {
    Property {
        name: "money".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// The village with a money property on both types (households start with 100, the bakery 0),
/// guarded by `fixed_money` if `guarded`, plus the extra module `extra` if given.
fn village_with_money(guarded: bool, extra: Option<&str>) -> Manifest {
    let mut manifest = village();
    for entity_type in &mut manifest.entity_types {
        entity_type.properties.push(money_property());
    }
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(100).into()));
    if guarded {
        manifest.modules.push(ModuleUse {
            id: "fixed_money".to_string(),
            version: 1,
            parameters: vec![("property".to_string(), Value::String("money".to_string()))],
        });
        manifest
            .absent
            .retain(|category| *category != Category::Finance);
    }
    if let Some(id) = extra {
        manifest.modules.push(uses(id));
    }
    manifest
}

fn money_of(model: &Model, id: EntityId) -> i64 {
    match model.world().property(id, "money") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

fn total(model: &Model) -> i64 {
    model
        .world()
        .entity_ids()
        .map(|id| money_of(model, id))
        .sum()
}

fn split(model: &Model) -> (Vec<EntityId>, EntityId) {
    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    let (households, others): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|id| model.world().property(*id, "need").is_ok());
    (households, others[0])
}

#[test]
fn the_village_with_money_matches_ticket_08_for_a_year_and_nobodys_money_moves() {
    let mut model = Model::start(village_with_money(true, None), &catalogue()).unwrap();
    let (households, bakery) = split(&model);
    for day in 1..=365_i64 {
        assert_eq!(model.step(), Ok(day as u64));
        common::assert_village_day(model.world(), bakery, &households, day);
        for id in &households {
            assert_eq!(money_of(&model, *id), 100, "day {day}");
        }
        assert_eq!(money_of(&model, bakery), 0, "day {day}");
    }
}

/// One random valid payment a day: a random payer with money pays a random other entity.
fn install_random_payer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("pay", "settlement", |tick| {
        let ids: Vec<EntityId> = tick.entity_ids().collect();
        let last = ids.len() as i64 - 1;
        let mut random = tick.random("pick");
        let from = ids[random.between(0, last)? as usize];
        let to = ids[random.between(0, last)? as usize];
        let held = |id| match tick.property(id, "money") {
            Ok(Value::Integer(n)) => n,
            _ => 0,
        };
        if from == to || held(from) == 0 {
            return Ok(());
        }
        let (from_after, to_after) = {
            let amount = random.between(1, held(from))?;
            (held(from) - amount, held(to) + amount)
        };
        let mut tx = tick.begin("pay", None, &[], &[])?;
        tx.set_property(from, "money", Value::Integer(from_after))?;
        tx.set_property(to, "money", Value::Integer(to_after))?;
        tx.commit()?;
        Ok(())
    }));
    Ok(())
}

/// Makes one unit of money on day 3, out of nothing.
fn install_money_maker(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("mint", "settlement", |tick| {
        if tick.number() == 3 {
            let id = tick.entity_ids().next().unwrap();
            let Ok(Value::Integer(held)) = tick.property(id, "money") else {
                return Err("no money".into());
            };
            let mut tx = tick.begin("mint", None, &[], &[])?;
            tx.set_property(id, "money", Value::Integer(held + 1))?;
            tx.commit()?;
        }
        Ok(())
    }));
    Ok(())
}

fn modules() -> Vec<econlab_model::Module> {
    let mut all = catalogue();
    all.push(module(
        "random_payer",
        vec![],
        vec![],
        vec![],
        install_random_payer,
    ));
    all.push(module(
        "money_maker",
        vec![],
        vec![],
        vec![],
        install_money_maker,
    ));
    all
}

/// Every day's total, then the events and every property of every entity after a year.
fn payment_run(seed: u64) -> (Vec<i64>, Vec<Event>, Vec<Vec<Value>>, Vec<i64>) {
    let mut manifest = village_with_money(true, Some("random_payer"));
    manifest.seed = seed;
    let mut model = Model::start(manifest, &modules()).unwrap();
    let mut totals = vec![];
    for _ in 0..365 {
        model.step().unwrap();
        totals.push(total(&model));
    }
    let world = model.world();
    let properties = world
        .entity_ids()
        .map(|id| {
            let type_name = world.type_name(id).unwrap();
            let declared = &world.entity_type(type_name).unwrap().properties;
            declared
                .iter()
                .map(|p| world.property(id, &p.name).unwrap())
                .collect()
        })
        .collect();
    let money = world.entity_ids().map(|id| money_of(&model, id)).collect();
    (totals, model.take_events(), properties, money)
}

#[test]
fn random_payments_keep_the_total_at_1000_move_money_and_depend_only_on_the_seed() {
    let first = payment_run(1);
    assert!(first.0.iter().all(|t| *t == 1000), "{:?}", first.0);
    let mut start = vec![100; 10];
    start.push(0);
    assert_ne!(first.3, start, "money never moved");
    assert_eq!(first.3.iter().sum::<i64>(), 1000);

    assert_eq!(payment_run(1), first);
    assert_ne!(payment_run(2), first);
}

#[test]
fn making_money_stops_the_simulation_naming_the_supply_check() {
    let mut model =
        Model::start(village_with_money(true, Some("money_maker")), &modules()).unwrap();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    let error = model.step().unwrap_err();
    let StepError::Process {
        tick: 3, reason, ..
    } = &error
    else {
        panic!("{error:?}");
    };
    assert!(reason.contains("fixed_money/supply"), "{reason}");
    assert_eq!(model.step(), Err(error.clone()));
    assert_eq!(model.tick(), 2);
    assert_eq!(total(&model), 1000);
}

#[test]
fn without_the_module_the_money_property_alone_does_not_stop_anyone_making_money() {
    let mut model =
        Model::start(village_with_money(false, Some("money_maker")), &modules()).unwrap();
    for day in 1..=4 {
        assert_eq!(model.step(), Ok(day));
    }
    assert_eq!(total(&model), 1001);
}
