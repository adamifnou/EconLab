//! `examples/varied-village.json`: the growth village whose households and bakeries differ
//! through their own properties. It runs a year passing the growth village's daily checks, and
//! its agents really differ.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Value, World};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

fn whole(world: &World, id: EntityId, property: &str) -> i64 {
    match world.property(id, property) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{property} of {id:?} is {other:?}"),
    }
}

fn total(world: &World, entity_type: &str, property: &str) -> i64 {
    world
        .living(entity_type)
        .map(|id| whole(world, id, property))
        .sum()
}

fn distinct(world: &World, entity_type: &str, property: &str) -> BTreeSet<i64> {
    world
        .living(entity_type)
        .map(|id| whole(world, id, property))
        .collect()
}

#[test]
fn the_varied_village_runs_a_year_with_agents_that_differ() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let manifest = Manifest::from_text(&text).unwrap();
    assert_eq!(
        manifest.to_text(),
        text,
        "the file is not in canonical form"
    );

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let people = model.world().living("person").count();
    assert_eq!(people, 1_000);

    // Starting draws differ from agent to agent and stay inside their ranges.
    let world = model.world();
    assert_eq!(
        distinct(world, "household", "need_swing"),
        BTreeSet::from([0, 1, 2])
    );
    assert_eq!(
        distinct(world, "household", "reserve_own"),
        (0..=6).collect::<BTreeSet<_>>()
    );
    assert_eq!(
        distinct(world, "household", "wage_change_own"),
        (1..=10).collect::<BTreeSet<_>>()
    );
    assert!(distinct(world, "bakery", "price_change_own").len() > 1);

    for day in 1..=360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();
        assert!(
            world.living("bakery").count() > 0,
            "day {day}: no open bakery"
        );
        let living = world.living("person").count();
        assert!(
            (people / 2..=people + people / 2).contains(&living),
            "day {day}: {living} people"
        );
        let money = total(world, "household", "money") + total(world, "bakery", "money");
        assert!(money > 0, "day {day}: no money circulating");
        if day > 10 {
            let (need, unmet) = (
                total(world, "household", "need_today"),
                total(world, "household", "unmet"),
            );
            assert!(unmet < need, "day {day}: unmet {unmet} of need {need}");
        }
    }

    let world = model.world();
    assert!(
        distinct(world, "bakery", "price").len() > 1,
        "all prices equal"
    );
    assert!(
        distinct(world, "household", "wage").len() > 1,
        "all wages equal"
    );
    assert!(
        distinct(world, "household", "need_today").len() > 1,
        "all needs equal"
    );
}
