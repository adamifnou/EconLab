//! `random_need`: each household's need moves by a random amount each day.

use std::collections::BTreeSet;

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{set_parameter, village_with};

const HOUSEHOLDS: usize = 200;
const DAYS: usize = 30;

/// Every household's `need_today` after each of 30 days, in a village of 200 households with
/// this base need, running `random_need` with this variation instead of `subsistence`.
fn need_today_history(need: i64, variation: i64, seed: u64) -> Vec<Vec<i64>> {
    let mut manifest = village_with(&[need; HOUSEHOLDS], 100_000);
    manifest.seed = seed;
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "subsistence")
        .unwrap();
    used.id = "random_need".to_string();
    used.version = 1;
    set_parameter(
        &mut manifest,
        "random_need",
        "variation",
        Value::Integer(variation),
    );
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "need_today".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0),
            unit: None,
            mutable: true,
        });

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(HOUSEHOLDS).collect();
    let mut history = vec![];
    for _ in 0..DAYS {
        let (_, failure) = model.step_days(1);
        assert_eq!(failure, None);
        let world = model.world();
        let day = households.iter().map(|id| {
            assert_eq!(world.property(*id, "need"), Ok(Value::Integer(need)));
            match world.property(*id, "need_today").unwrap() {
                Value::Integer(n) => n,
                other => panic!("{other:?}"),
            }
        });
        history.push(day.collect());
    }
    history
}

fn values(history: &[Vec<i64>]) -> BTreeSet<i64> {
    history.iter().flatten().copied().collect()
}

#[test]
fn each_households_need_today_is_its_need_plus_or_minus_the_variation_and_never_below_zero() {
    // Need 3, variation 2, over 200 households and 30 days: all of 1..=5 occur, nothing else.
    assert_eq!(
        values(&need_today_history(3, 2, 7)),
        BTreeSet::from([1, 2, 3, 4, 5])
    );
    // Need 1, variation 3: 1 - 3 floors at 0, and the top is 4.
    assert_eq!(
        values(&need_today_history(1, 3, 7)),
        BTreeSet::from([0, 1, 2, 3, 4])
    );
}

#[test]
fn need_today_follows_the_seed() {
    let first = need_today_history(3, 2, 7);
    assert_eq!(first, need_today_history(3, 2, 7));
    assert_ne!(first, need_today_history(3, 2, 8));
}
