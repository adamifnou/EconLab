//! `examples/wheat-village.json`: a depletion economy. Bakeries bake bread from labour and a
//! starting stock of wheat that nothing replenishes, households differ through their own
//! properties, and one rule lets hungry households work longer. It runs a year passing the
//! daily checks, and its rule really matches somebody.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Status, Value, World};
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

/// Wheat held by every entity in the world, living or not.
fn wheat_in_world(world: &World) -> i64 {
    world
        .entity_ids()
        .map(|id| {
            world
                .stock(id, "wheat")
                .expect("every entity can hold wheat")
        })
        .sum()
}

fn mean(values: &[i64]) -> f64 {
    values.iter().sum::<i64>() as f64 / values.len().max(1) as f64
}

#[test]
fn the_wheat_village_runs_a_year_until_its_wheat_runs_out() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/wheat-village.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let manifest = Manifest::from_text(&text).unwrap();
    assert_eq!(
        manifest.to_text(),
        text,
        "the file is not in canonical form"
    );

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let starting_people = model.world().living("person").count();
    let starting_wheat = wheat_in_world(model.world());
    let money_at_start = total(model.world(), "household", "money")
        + total(model.world(), "bakery", "money")
        + total(model.world(), "state", "money");
    assert!(starting_wheat > 0, "no wheat to bake with");
    assert!(money_at_start > 0, "no money to start with");

    // Starting draws differ from agent to agent and stay inside their ranges.
    let world = model.world();
    assert_eq!(
        distinct(world, "household", "need_swing"),
        BTreeSet::from([0, 1, 2])
    );
    assert!(distinct(world, "household", "reserve_own").len() > 1);
    assert!(distinct(world, "household", "wage_change_own").len() > 1);
    assert!(distinct(world, "bakery", "price_change_own").len() > 1);

    let mut previous_wheat = starting_wheat;
    let mut wheat_out_on: Option<u64> = None;
    let mut rule_matches = 0;
    let mut unmet_by_day = Vec::new();

    for day in 1..=360u64 {
        // The rule `hungry-hours` reads each household's own `unmet`, as the world stands now.
        let hungry: Vec<EntityId> = model
            .world()
            .living("household")
            .filter(|&id| whole(model.world(), id, "unmet") > 0)
            .collect();

        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();

        for id in hungry {
            if world.status(id) == Ok(Status::Active) {
                rule_matches += 1;
                assert!(
                    whole(world, id, "hours") >= 10,
                    "day {day}: hungry household {id:?} did not work 10 hours"
                );
            }
        }

        let wheat = wheat_in_world(world);
        assert!(
            wheat <= previous_wheat,
            "day {day}: wheat rose {previous_wheat} to {wheat}"
        );
        previous_wheat = wheat;
        if wheat == 0 && wheat_out_on.is_none() {
            wheat_out_on = Some(day);
        }

        assert!(
            world.living("bakery").count() > 0,
            "day {day}: no open bakery"
        );
        let living = world.living("person").count();
        assert!(
            (starting_people / 2..=starting_people + starting_people / 2).contains(&living),
            "day {day}: {living} people"
        );
        let money = total(world, "household", "money")
            + total(world, "bakery", "money")
            + total(world, "state", "money");
        assert_eq!(money, money_at_start, "day {day}: money changed");

        unmet_by_day.push(total(world, "household", "unmet"));
    }

    assert!(rule_matches > 0, "the rule never matched a household");
    let ran_out = wheat_out_on.expect("the wheat never ran out within the year");

    let world = model.world();
    assert!(
        distinct(world, "bakery", "price").len() > 1,
        "all prices equal"
    );
    assert!(
        distinct(world, "household", "need_today").len() > 1,
        "all needs equal"
    );

    let bread = world.stock_flow("bread").unwrap();
    let before = &unmet_by_day[..(ran_out as usize - 1)];
    let after = &unmet_by_day[(ran_out as usize - 1)..];
    eprintln!(
        "wheat-village: starting wheat {starting_wheat}; wheat ran out on day {ran_out}; \
         bread produced {}, eaten or lost {}; \
         mean daily unmet need before {:.1}, from day {ran_out} on {:.1}; \
         living people at start {starting_people}, at end {}; rule matched {rule_matches} times",
        bread.inflows,
        bread.outflows,
        mean(before),
        mean(after),
        world.living("person").count(),
    );
}
