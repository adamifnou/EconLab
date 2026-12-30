//! Rounding of the price step in `adjusting_prices`: percentages keep differing at low prices.

use std::collections::BTreeSet;

use econlab_kernel::{Property, Value, ValueType};
use econlab_model::{Manifest, Model};

mod common;
use common::{adjusting_manifest, market_modules, transfers};

/// `count` households offering one hour at `wage`, each with its own `step` percentage from
/// `percent_of(position)`, and one producer holding `producer_money` to hire with.
fn world(
    count: usize,
    wage: i64,
    producer_money: i64,
    percent_of: impl Fn(usize) -> i64,
) -> Manifest {
    let households = vec![(0, 0, 1, wage); count];
    let mut manifest = adjusting_manifest((0, 0), 1, &households, &[(producer_money, 0, 1)]);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "step".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(100),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    for (position, group) in manifest.initial[..count].iter_mut().enumerate() {
        group.values.push((
            "step".to_string(),
            Value::Integer(percent_of(position)).into(),
        ));
    }
    for (name, value) in &mut manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "adjusting_prices")
        .unwrap()
        .parameters
    {
        if name == "wage_change" {
            *value = Value::String("step".to_string());
        }
    }
    manifest
}

fn wage_of(model: &Model, id: econlab_kernel::EntityId) -> i64 {
    match model.world().property(id, "wage") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_cut_at_a_low_wage_does_not_put_sellers_with_different_percentages_on_one_wage() {
    // 1,000 households at wage 17 with percentages 1 to 10; the producer can pay for 800 hours,
    // so 20% of the supply goes unsold and cuts its wage.
    let manifest = world(1000, 17, 800 * 17, |position| 1 + (position % 10) as i64);
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let events = model.take_events();
    let hired: BTreeSet<_> = transfers(&events, 1, "hire").iter().map(|t| t.0).collect();
    assert_eq!(hired.len(), 800, "setup: 800 of the 1,000 hours are bought");
    let cut: BTreeSet<i64> = ids[..1000]
        .iter()
        .filter(|id| !hired.contains(id))
        .map(|id| wage_of(&model, *id))
        .collect();
    assert!(
        cut.len() >= 2,
        "the 200 sellers that cut all landed on the same wage: {cut:?}"
    );
}

/// 1,000 unsold sellers at `wage` and `percent`: every step is `low` or `low + 1`, and the mean
/// is `mean`.
fn average_step(wage: i64, percent: i64, low: i64, mean: f64) {
    let mut model = Model::start(world(1000, wage, 0, |_| percent), &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let steps: Vec<i64> = ids[..1000]
        .iter()
        .map(|id| wage - wage_of(&model, *id))
        .collect();
    assert!(
        steps.iter().all(|step| [low, low + 1].contains(step)),
        "steps other than {low} and {}: {:?}",
        low + 1,
        steps.iter().collect::<BTreeSet<_>>()
    );
    let got = steps.iter().sum::<i64>() as f64 / 1000.0;
    assert!((got - mean).abs() < 0.1, "mean step {got}, expected {mean}");
}

#[test]
fn the_average_step_is_price_times_percent_over_100_and_each_step_is_one_of_the_two_whole_numbers_around_it()
 {
    // At 150 and 3% the step is 4.5: 4 or 5.
    average_step(150, 3, 4, 4.5);
}

#[test]
fn a_lopsided_remainder_gives_the_lower_step_more_often_than_the_higher() {
    // At 110 and 3% the step is 3.3: 3 seven times in ten, so a fair coin (3.5) would fail.
    average_step(110, 3, 3, 3.3);
}

#[test]
fn a_sellers_rounding_draw_does_not_depend_on_the_sellers_cheaper_than_it() {
    // The same seed and 200 shops at 150 (step 4.5) with one loaf unsold each; the second world
    // adds one cheaper shop (step 3.3), created last, which sorts first among the sellers.
    let prices_after = |extra: bool| -> Vec<i64> {
        let mut producers = vec![(0, 1, 150); 200];
        if extra {
            producers.push((0, 1, 110));
        }
        let manifest = adjusting_manifest((0, 3), 7, &[], &producers);
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<_> = model.world().entity_ids().collect();
        model.step().unwrap();
        ids[..200]
            .iter()
            .map(|id| match model.world().property(*id, "price") {
                Ok(Value::Integer(n)) => n,
                other => panic!("{other:?}"),
            })
            .collect()
    };
    let alone = prices_after(false);
    assert!(
        alone.contains(&145) && alone.contains(&146),
        "setup: rounding goes both ways"
    );
    assert_eq!(
        alone,
        prices_after(true),
        "an extra cheaper seller changed other sellers' new prices"
    );
}

/// 1,000 unsold sellers at `wage` and `percent` whose step is below 1: every step is 0 or 1, and
/// the mean is `mean`.
fn steps_below_one(wage: i64, percent: i64, mean: f64) {
    let mut model = Model::start(world(1000, wage, 0, |_| percent), &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let steps: Vec<i64> = ids[..1000]
        .iter()
        .map(|id| wage - wage_of(&model, *id))
        .collect();
    assert!(
        steps.iter().all(|step| [0, 1].contains(step)),
        "steps other than 0 and 1: {:?}",
        steps.iter().collect::<BTreeSet<_>>()
    );
    let got = steps.iter().sum::<i64>() as f64 / 1000.0;
    assert!(
        (got - mean).abs() < 0.04,
        "mean step {got}, expected {mean}"
    );
}

#[test]
fn below_a_step_of_1_the_step_is_0_or_1_and_averages_price_times_percent_over_100() {
    // 17 at 3% is 0.51; 2 at 5% is 0.1. No minimum of 1 lifts either.
    steps_below_one(17, 3, 0.51);
    steps_below_one(2, 5, 0.1);
}

#[test]
fn a_percentage_of_zero_gives_a_step_of_zero() {
    let mut model = Model::start(world(1000, 150, 0, |_| 0), &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    assert!(ids[..1000].iter().all(|id| wage_of(&model, *id) == 150));
}
