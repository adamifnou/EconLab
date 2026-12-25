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
