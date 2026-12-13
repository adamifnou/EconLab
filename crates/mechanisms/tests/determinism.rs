//! The same seed gives the same run, with ties in a shortage.

use econlab_kernel::{Event, StockFlow, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::{one_loaf_a_day, set_parameter, village_with};

type Outcome = (Vec<(i64, Value)>, StockFlow, StockFlow, Vec<Event>);

fn outcome(manifest: Manifest) -> Outcome {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
    }
    let world = model.world();
    let ends = world
        .entity_ids()
        .map(|id| {
            let unmet = world.property(id, "unmet").unwrap_or(Value::Null);
            (world.stock(id, "bread").unwrap(), unmet)
        })
        .collect();
    let flows = (
        world.stock_flow("bread").unwrap(),
        world.stock_flow("labour").unwrap(),
    );
    (ends, flows.0, flows.1, model.take_events())
}

#[test]
fn two_runs_of_a_shortage_village_are_identical_and_another_seed_differs() {
    let first = outcome(one_loaf_a_day());
    assert_eq!(first, outcome(one_loaf_a_day()));
    let other = outcome(Manifest {
        seed: one_loaf_a_day().seed + 1,
        ..one_loaf_a_day()
    });
    assert_ne!(first.3, other.3);
}

/// Three households wanting 3 and keeping a reserve of 20, and 11 loaves a day: more than
/// the meals, so the leftover 2 loaves are shared by a second-round draw.
fn reserve_village() -> Manifest {
    let mut manifest = village_with(&[3, 3, 3], 0);
    manifest.initial[0].values[1].1 = Value::Integer(11).into();
    set_parameter(
        &mut manifest,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut manifest, "recipe", "good_per_batch", Value::Integer(1));
    set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(20));
    manifest
}

#[test]
fn two_runs_whose_second_round_draws_are_identical_and_another_seed_differs() {
    let first = outcome(reserve_village());
    assert_eq!(first, outcome(reserve_village()));
    let other = outcome(Manifest {
        seed: reserve_village().seed + 1,
        ..reserve_village()
    });
    assert_ne!(first.3, other.3);
}
