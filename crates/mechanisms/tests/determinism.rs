//! The same seed gives the same run, with ties in a shortage.

use econlab_kernel::{Event, StockFlow, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::one_loaf_a_day;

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
