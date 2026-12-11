//! A saved `issued_money` world carries on as if it had never stopped, and runs are repeatable.

use econlab_kernel::{StepError, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::{holders, issued_village, number, policy, world_of};

/// Everything observable about a model: the tick, and every entity's properties and status.
fn observe(model: &Model) -> Vec<String> {
    let world = model.world();
    let mut out = vec![format!("tick {}", model.tick())];
    for id in world.entity_ids() {
        let kind = world.type_name(id).unwrap();
        let props: Vec<Value> = world
            .entity_type(kind)
            .unwrap()
            .properties
            .iter()
            .map(|p| world.property(id, &p.name).unwrap())
            .collect();
        out.push(format!(
            "{id:?} {kind} {:?} {props:?}",
            world.status(id).unwrap()
        ));
    }
    out
}

type Day = (Vec<String>, String);

fn run(manifest: &Manifest, days: u64) -> Vec<Day> {
    let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
    let mut out = vec![(observe(&model), format!("{:?}", model.take_events()))];
    for day in 1..=days {
        assert_eq!(model.step(), Ok(day));
        out.push((observe(&model), format!("{:?}", model.take_events())));
    }
    out
}

/// Issuing 7 a day to three holders (always rounded), and 7 a day to the village's households.
fn manifests() -> [(&'static str, Manifest); 2] {
    let rounded = world_of(
        vec![holders("household", 3, 1)],
        policy("household", 7, "day"),
    );
    [
        ("three holders", rounded),
        ("village", issued_village("household", 7)),
    ]
}

#[test]
fn a_run_saved_and_loaded_after_day_10_matches_an_uninterrupted_one_to_day_30() {
    for (name, manifest) in manifests() {
        let expected = run(&manifest, 30);
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.take_events();
        for day in 1..=10 {
            assert_eq!(model.step(), Ok(day), "{name}");
        }
        let text = model.save().unwrap();
        let mut loaded = Model::load(&text, &catalogue()).unwrap();
        assert!(loaded.take_events().is_empty(), "{name}");
        assert_eq!(observe(&loaded), expected[10].0, "{name}: loaded");
        for (day, (state, events)) in expected.iter().enumerate().skip(11) {
            assert_eq!(loaded.step(), Ok(day as u64), "{name}");
            assert_eq!(&observe(&loaded), state, "{name}: day {day}");
            assert_eq!(
                &format!("{:?}", loaded.take_events()),
                events,
                "{name}: events of day {day}"
            );
        }
    }
}

/// A module whose process, on day 15, gives the first household 3 money out of nothing.
fn greedy() -> econlab_model::Module {
    common::module("greedy", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("take", "settlement", |tick| {
            if tick.number() == 15 {
                let first = tick.entity_ids().nth(1).unwrap();
                let mut tx = tick.begin("take", None, &[], &[])?;
                let now = match tx.property(first, "money")? {
                    Value::Integer(n) => n,
                    other => panic!("{other:?}"),
                };
                tx.set_property(first, "money", Value::Integer(now + 3))?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_loaded_world_still_refuses_money_nobody_recorded() {
    let mut manifest = world_of(
        vec![holders("household", 3, 1)],
        policy("household", 7, "day"),
    );
    manifest.modules.push(common::uses("greedy"));
    let mut modules = catalogue();
    modules.push(greedy());
    let mut model = Model::start(manifest, &modules).unwrap();
    for day in 1..=10 {
        assert_eq!(model.step(), Ok(day));
    }
    let text = model.save().unwrap();
    let mut loaded = Model::load(&text, &modules).unwrap();
    for day in 11..=14 {
        assert_eq!(loaded.step(), Ok(day));
    }
    let Err(StepError::Process {
        tick: 15, reason, ..
    }) = loaded.step()
    else {
        panic!("expected the supply check to stop day 15");
    };
    assert!(reason.contains("issued_money/supply"), "{reason}");
    // Day 15's policy had already run; the refused 3 did not happen.
    assert_eq!(loaded.tick(), 14);
    let bank = loaded.world().entity_ids().next().unwrap();
    assert_eq!(number(loaded.world(), bank, "destroyed"), 0);
    let held: i64 = loaded
        .world()
        .entity_ids()
        .filter_map(|id| match loaded.world().property(id, "money") {
            Ok(Value::Integer(n)) => Some(n),
            _ => None,
        })
        .sum();
    assert_eq!(held, number(loaded.world(), bank, "issued"));
}

#[test]
fn the_same_seed_gives_the_same_run_and_another_seed_differs_where_shares_are_rounded() {
    for (name, manifest) in manifests() {
        assert_eq!(run(&manifest, 30), run(&manifest, 30), "{name}: same seed");
        let base = run(&manifest, 30);
        let differs = (2..=20_u64).any(|seed| {
            let mut other = manifest.clone();
            other.seed = seed;
            run(&other, 30) != base
        });
        assert!(differs, "{name}: no other seed differs");
    }
}
