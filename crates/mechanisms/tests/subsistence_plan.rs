//! `subsistence` with a `plan`: each tick wants its share of the period's plan, whatever is held.

use econlab_kernel::{Period, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::expectations::{whole, whole_of};
use common::{bakery, household, set_parameter, village_of};

/// One household with this need and bread held and a `plan` of `plan` goods, on a 21-tick month.
fn planned_village(need: i64, bread: i64, plan: i64) -> Manifest {
    let mut agent = household(need, 0, bread);
    agent
        .values
        .push(("plan".to_string(), Value::Integer(plan).into()));
    let mut manifest = village_of(vec![agent, bakery(0)]);
    manifest.calendar.periods.push(Period {
        name: "month".to_string(),
        ticks: 21,
    });
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("plan", None));
    for (name, value) in [
        ("plan", Value::String("plan".to_string())),
        ("plan_period", Value::String("month".to_string())),
    ] {
        set_parameter(&mut manifest, "subsistence", name, value);
    }
    manifest
}

#[test]
fn a_plan_of_42_goods_over_a_21_tick_month_wants_2_each_tick_even_when_holding_stock() {
    // Holding 5 loaves with need 1: neither the stock nor the need changes the want.
    let mut model = Model::start(planned_village(1, 5, 42), &catalogue()).unwrap();
    let household = model.world().entity_ids().next().unwrap();
    for tick in 1..=21 {
        assert_eq!(model.step_days(1).1, None);
        assert_eq!(whole_of(&model, household, "wanted"), 2, "tick {tick}");
    }
}

/// Each of 12 households' `wanted` over the 21 ticks, for a plan of `plan` sub-units at `scale`.
fn month_of_wants(plan: i64, scale: i64) -> Vec<Vec<i64>> {
    let mut manifest = planned_village(1, 0, plan);
    manifest.initial[0].count = 12;
    set_parameter(
        &mut manifest,
        "subsistence",
        "plan_scale",
        Value::Integer(scale),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(12).collect();
    let mut wants = vec![vec![]; 12];
    for _ in 0..21 {
        assert_eq!(model.step_days(1).1, None);
        for (at, id) in households.iter().enumerate() {
            wants[at].push(whole_of(&model, *id, "wanted"));
        }
    }
    wants
}

#[test]
fn a_plan_of_43_wants_2_or_3_a_tick_summing_to_43_with_the_extra_unit_on_varying_ticks() {
    for (plan, scale) in [(43, 1), (43_000, 1000)] {
        let wants = month_of_wants(plan, scale);
        let mut extra_ticks = vec![];
        for month in &wants {
            assert_eq!(month.iter().sum::<i64>(), 43, "plan {plan}: {month:?}");
            assert!(month.iter().all(|w| *w == 2 || *w == 3), "{month:?}");
            extra_ticks.push(month.iter().position(|w| *w == 3).unwrap());
        }
        extra_ticks.sort();
        extra_ticks.dedup();
        assert!(
            extra_ticks.len() >= 2,
            "plan {plan}: always tick {extra_ticks:?}"
        );
    }
}

#[test]
fn a_plan_of_63_wants_3_a_tick_whatever_the_need_and_urgent_is_the_unheld_need_capped_by_the_want()
{
    // (need, held, plan, wanted, urgent) on the first tick of a 21-tick month.
    let cases = [
        (1, 0, 63, 3, 1), // the need, not the want of 3
        (5, 0, 21, 1, 1), // capped by the want of 1
        (5, 0, 63, 3, 3), // capped by the want of 3
        (3, 2, 63, 3, 1), // need less held
        (1, 1, 63, 3, 0), // holding the need
        (1, 4, 63, 3, 0), // holding more than the need: never below 0
    ];
    for (need, held, plan, wanted, urgent) in cases {
        let mut model = Model::start(planned_village(need, held, plan), &catalogue()).unwrap();
        let household = model.world().entity_ids().next().unwrap();
        let case = format!("need {need} held {held} plan {plan}");
        assert_eq!(model.step_days(1).1, None, "{case}");
        assert_eq!(whole_of(&model, household, "wanted"), wanted, "{case}");
        assert_eq!(whole_of(&model, household, "urgent"), urgent, "{case}");
    }
    // A plan of 63 wants 3 on every tick of the month, with a need of 1.
    let mut model = Model::start(planned_village(1, 0, 63), &catalogue()).unwrap();
    let household = model.world().entity_ids().next().unwrap();
    for tick in 1..=21 {
        assert_eq!(model.step_days(1).1, None);
        assert_eq!(whole_of(&model, household, "wanted"), 3, "tick {tick}");
    }
}

#[test]
fn with_a_plan_the_household_eats_everything_it_holds_and_unmet_is_the_need_not_eaten() {
    // The bakery holds nothing, so nothing is bought: (need, held, unmet) after the first tick.
    let cases = [(1, 4, 0), (5, 2, 3), (2, 0, 2), (3, 3, 0)];
    for (need, held, unmet) in cases {
        let mut model = Model::start(planned_village(need, held, 63), &catalogue()).unwrap();
        let household = model.world().entity_ids().next().unwrap();
        let case = format!("need {need} held {held}");
        assert_eq!(model.step_days(1).1, None, "{case}");
        assert_eq!(model.world().stock(household, "bread"), Ok(0), "{case}");
        assert_eq!(whole_of(&model, household, "unmet"), unmet, "{case}");
    }
}
