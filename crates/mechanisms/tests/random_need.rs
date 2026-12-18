//! `random_need`: each household's need moves by a random amount each day.

use std::collections::BTreeSet;

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{Manifest, Model};

mod common;
use common::{adjusting_village, bakery, household, set_parameter, village_of, village_with};

const HOUSEHOLDS: usize = 200;
const DAYS: usize = 30;

/// The manifest with `subsistence` replaced by `random_need` v1 at this variation, and the
/// households given the `need_today` it writes.
fn with_random_need(mut manifest: Manifest, variation: i64) -> Manifest {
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
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    manifest
}

/// Every household's `need_today` after each of 30 days, in a village of 200 households with
/// this base need, running `random_need` with this variation instead of `subsistence`.
fn need_today_history(need: i64, variation: i64, seed: u64) -> Vec<Vec<i64>> {
    need_today_history_of(HOUSEHOLDS, need, variation, seed)
}

fn need_today_history_of(count: usize, need: i64, variation: i64, seed: u64) -> Vec<Vec<i64>> {
    let mut manifest = village_with(&vec![need; count], 100_000);
    manifest.seed = seed;
    let manifest = with_random_need(manifest, variation);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(count).collect();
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

/// The day-by-day summaries of 30 days, with `need_today` left out.
fn summaries(manifest: Manifest) -> Vec<serde_json::Value> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    (0..30)
        .map(|_| {
            let (_, failure) = model.step_days(1);
            assert_eq!(failure, None);
            let mut summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();
            summary["properties"]["household"]
                .as_object_mut()
                .unwrap()
                .remove("need_today");
            summary
        })
        .collect()
}

#[test]
fn with_no_variation_random_need_runs_exactly_like_subsistence_under_each_allocation() {
    for (name, manifest) in [
        ("administrative_allocation", village()),
        ("posted_prices", money_village()),
        ("adjusting_prices", adjusting_village(3, 10, 10)),
    ] {
        assert_eq!(
            summaries(with_random_need(manifest.clone(), 0)),
            summaries(manifest),
            "{name}"
        );
    }
}

#[test]
fn demand_uses_todays_draw_so_with_nothing_held_urgent_equals_need_today() {
    let mut groups: Vec<_> = (0..20).map(|_| household(3, 0, 0)).collect();
    groups.push(bakery(0));
    let manifest = with_random_need(village_of(groups), 2);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(20).collect();
    for day in 1..=10 {
        let (_, failure) = model.step_days(1);
        assert_eq!(failure, None);
        for id in &households {
            let world = model.world();
            assert_eq!(
                world.property(*id, "urgent"),
                world.property(*id, "need_today"),
                "day {day}"
            );
        }
    }
}

#[test]
fn variation_read_from_each_households_own_property_gives_each_its_own_spread() {
    // 50 households with own spread 0 then 50 with own spread 3, all with need 3.
    let mut groups = vec![];
    for spread in [0, 3] {
        for _ in 0..50 {
            let mut group = household(3, 0, 0);
            group
                .values
                .push(("spread".to_string(), Value::Integer(spread).into()));
            groups.push(group);
        }
    }
    groups.push(bakery(0));
    let mut manifest = with_random_need(village_of(groups), 0);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "spread".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(10),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    set_parameter(
        &mut manifest,
        "random_need",
        "variation",
        Value::String("spread".to_string()),
    );

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(100).collect();
    let (mut steady, mut varied) = (BTreeSet::new(), BTreeSet::new());
    for _ in 0..DAYS {
        let (_, failure) = model.step_days(1);
        assert_eq!(failure, None);
        for (at, id) in households.iter().enumerate() {
            let Ok(Value::Integer(n)) = model.world().property(*id, "need_today") else {
                panic!("need_today");
            };
            if at < 50 { &mut steady } else { &mut varied }.insert(n);
        }
    }
    assert_eq!(steady, BTreeSet::from([3]));
    assert_eq!(varied, BTreeSet::from([0, 1, 2, 3, 4, 5, 6]));
}

#[test]
fn a_households_draws_do_not_depend_on_how_many_other_households_there_are() {
    let of = |count| need_today_history_of(count, 3, 2, 7);
    let (small, large) = (of(6), of(50));
    for at in [0, 5] {
        let column = |history: &[Vec<i64>]| history.iter().map(|day| day[at]).collect::<Vec<_>>();
        assert_eq!(column(&small), column(&large), "household {at}");
    }
}
