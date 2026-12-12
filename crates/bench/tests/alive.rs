//! The 1,000-person benchmark village stays alive for 120 days.
//!
//! Checked at the end of every day: at least one bakery is open (`living("bakery")` is not
//! empty), and the households are not all unfed. Unmet need is the sum of the `unmet`
//! property over living households, need is the sum of their `need` property, and unmet
//! must stay below need (some bread is eaten). The bread check starts after a 10-day
//! start-up, since the bakery has no bread on the first days.

use econlab_bench::growth_village;
use econlab_kernel::{Value, World};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

fn total(world: &World, property: &str) -> i64 {
    world
        .living("household")
        .map(|id| match world.property(id, property) {
            Ok(Value::Integer(n)) => n,
            other => panic!("{property} of {id:?} is {other:?}"),
        })
        .sum()
}

#[test]
fn a_thousand_people_keep_a_bakery_open_and_some_bread_eaten_for_120_days() {
    let mut model = Model::start(growth_village(1_000), &catalogue()).unwrap();
    for day in 1..=120 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();
        let bakeries = world.living("bakery").count();
        assert!(bakeries > 0, "day {day}: no open bakery");
        if day <= 10 {
            continue;
        }
        let (need, unmet) = (total(world, "need"), total(world, "unmet"));
        assert!(unmet < need, "day {day}: unmet {unmet} of need {need}");
    }
}
