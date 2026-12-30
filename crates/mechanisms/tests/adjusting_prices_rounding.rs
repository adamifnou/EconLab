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

fn wage(model: &Model, id: econlab_kernel::EntityId) -> i64 {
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
        .map(|id| wage(&model, *id))
        .collect();
    assert!(
        cut.len() >= 2,
        "the 200 sellers that cut all landed on the same wage: {cut:?}"
    );
}

#[test]
fn the_average_step_is_price_times_percent_over_100_and_each_step_is_one_of_the_two_whole_numbers_around_it()
 {
    // 1,000 unsold sellers at 150 and 3%: 4.5 on average, so every step is 4 or 5.
    let mut model = Model::start(world(1000, 150, 0, |_| 3), &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let steps: Vec<i64> = ids[..1000]
        .iter()
        .map(|id| 150 - wage(&model, *id))
        .collect();
    assert!(
        steps.iter().all(|step| [4, 5].contains(step)),
        "steps other than 4 and 5: {:?}",
        steps.iter().collect::<BTreeSet<_>>()
    );
    let mean = steps.iter().sum::<i64>() as f64 / 1000.0;
    assert!((mean - 4.5).abs() < 0.1, "mean step {mean}, expected 4.5");
}

#[test]
fn a_percentage_of_zero_gives_a_step_of_zero() {
    let mut model = Model::start(world(1000, 150, 0, |_| 0), &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    assert!(ids[..1000].iter().all(|id| wage(&model, *id) == 150));
}
