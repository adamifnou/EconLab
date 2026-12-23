//! The village with a central bank: who gets new money decides what the village makes.

use econlab_kernel::{EntityId, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{everyones_money, issued_village, number, of_type};

fn money(model: &Model, ids: &[EntityId]) -> i64 {
    ids.iter()
        .map(|id| number(model.world(), *id, "money"))
        .sum()
}

/// Money held by everyone equals what the bank issued less what it destroyed.
fn assert_supply(model: &Model, label: &str) {
    let world = model.world();
    let bank = of_type(world, "bank")[0];
    let held: i64 = everyones_money(world).iter().sum();
    let issued = number(world, bank, "issued");
    let destroyed = number(world, bank, "destroyed");
    assert_eq!(held, issued - destroyed, "{label}");
}

#[test]
fn issuing_10_a_day_to_households_or_to_the_bakery_matches_the_table() {
    for (holder, unsold_a_day) in [("household", 0), ("bakery", 5)] {
        let mut model = Model::start(issued_village(holder, 10), &catalogue()).unwrap();
        let households = of_type(model.world(), "household");
        let bakery = of_type(model.world(), "bakery")[0];
        for day in 1..=365_i64 {
            assert_eq!(model.step(), Ok(day as u64), "{holder}");
            let label = format!("{holder}, day {day}");
            let world = model.world();
            assert_eq!(number(world, bakery, "money"), 60, "{label}");
            for id in &households {
                assert_eq!(number(world, *id, "money"), day, "{label}");
                assert_eq!(number(world, *id, "unmet"), 0, "{label}");
            }
            assert_eq!(
                world.stock(bakery, "bread"),
                Ok(unsold_a_day * day),
                "{label}"
            );
            assert_supply(&model, &label);
            assert_eq!(
                money(&model, &[bakery]) + money(&model, &households),
                60 + 10 * day
            );
        }
    }
}

#[test]
fn withdrawing_10_a_day_from_the_bakery_starves_the_village_as_the_table_shows() {
    // Day: bakery, each household, loaves each eats, unsold loaves, all money.
    let table: [(i64, i64, i64, i64, i64); 6] = [
        (40, 1, 2, 5, 50),
        (40, 0, 2, 0, 40),
        (20, 1, 1, 5, 30),
        (20, 0, 1, 0, 20),
        (0, 1, 0, 5, 10),
        (0, 1, 0, 5, 10),
    ];
    let mut model = Model::start(issued_village("bakery", -10), &catalogue()).unwrap();
    let households = of_type(model.world(), "household");
    let bakery = of_type(model.world(), "bakery")[0];
    let bank = of_type(model.world(), "bank")[0];
    model.take_events();
    for day in 1..=30_usize {
        assert_eq!(model.step(), Ok(day as u64));
        let (at_bakery, each, eats, unsold, all) = table[(day - 1).min(5)];
        let label = format!("day {day}");
        let world = model.world();
        assert_eq!(number(world, bakery, "money"), at_bakery, "{label}");
        for id in &households {
            assert_eq!(number(world, *id, "money"), each, "{label}");
            assert_eq!(number(world, *id, "unmet"), 3 - eats, "{label}");
        }
        assert_eq!(world.stock(bakery, "bread"), Ok(unsold), "{label}");
        assert_eq!(
            money(&model, &[bakery]) + money(&model, &households),
            all,
            "{label}"
        );
        assert_supply(&model, &label);
        let withdrawals = model
            .take_events()
            .iter()
            .filter(|event| event.info.kind == "withdraw")
            .count();
        assert_eq!(withdrawals, usize::from(day <= 5), "{label}");
    }
    let world = model.world();
    assert_eq!(number(world, bank, "issued"), 60);
    assert_eq!(number(world, bank, "destroyed"), 50);
}

#[test]
fn money_held_equals_issued_less_destroyed_when_withdrawing_from_households() {
    let mut manifest = issued_village("household", -10);
    for (name, value) in &mut manifest.initial[0].values {
        if name == "money" {
            *value = Value::Integer(3).into();
        }
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_supply(&model, "day 0");
    for day in 1..=30 {
        assert_eq!(model.step(), Ok(day));
        assert_supply(&model, &format!("day {day}"));
    }
    let bank = of_type(model.world(), "bank")[0];
    assert!(number(model.world(), bank, "destroyed") > 0);
}

/// Every property and stock of every entity that is not the bank, by id.
fn village_state(model: &Model) -> Vec<String> {
    let world = model.world();
    let resources: Vec<&str> = model
        .manifest()
        .resources
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    world
        .entity_ids()
        .filter(|id| world.type_name(*id) != Ok("bank"))
        .map(|id| {
            let kind = world.type_name(id).unwrap();
            let props: Vec<String> = world
                .entity_type(kind)
                .unwrap()
                .properties
                .iter()
                .map(|p| common::show(&world.property(id, &p.name).unwrap()))
                .collect();
            let stocks: Vec<String> = resources
                .iter()
                .map(|r| format!("{:?}", world.stock(id, r)))
                .collect();
            format!("{id:?} {kind} {:?} {props:?} {stocks:?}", world.status(id))
        })
        .collect()
}

#[test]
fn issued_money_with_nothing_to_issue_runs_the_village_exactly_like_fixed_money() {
    let mut fixed = Model::start(econlab_mechanisms::money_village(), &catalogue()).unwrap();
    let idle = |extra: &[(&str, i64)], amount: i64| {
        let mut manifest = issued_village("household", amount);
        for (name, value) in extra {
            common::set_parameter(&mut manifest, "issued_money", name, Value::Integer(*value));
        }
        Model::start(manifest, &catalogue()).unwrap()
    };
    let mut others = [
        ("amount 0", idle(&[], 0)),
        ("scale_ppm 0", idle(&[("scale_ppm", 0)], 0)),
        ("once past the end", idle(&[("once", 400)], 10)),
    ];
    for (label, model) in &others {
        assert_eq!(
            village_state(&fixed),
            village_state(model),
            "{label}, start"
        );
    }
    for day in 1..=365_u64 {
        assert_eq!(fixed.step(), Ok(day));
        for (label, model) in others.iter_mut() {
            assert_eq!(model.step(), Ok(day), "{label}");
            assert_eq!(
                village_state(&fixed),
                village_state(model),
                "{label}, day {day}"
            );
        }
    }
}
