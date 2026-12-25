//! `planned_spending`: each household plans to buy the goods that its money buys at the mean
//! price, scaled by `z^alpha` (Lengnick 2013, eq. 12).

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::expectations::whole_of;
use common::planned_spending::manifest_with;

#[test]
fn a_household_with_a_hundred_goods_of_money_plans_to_buy_a_hundred_to_the_alpha() {
    // z = 10^11 / (1000 * 10^6) = 100 goods; 100^0.9 = 63.0957 goods = 63,095.7 milli-goods.
    let mut model = Model::start(
        manifest_with(100_000_000_000, 1_000_000, (9, 10)),
        &catalogue(),
    )
    .unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(1).1, None);
    let plan = whole_of(&model, agent, "plan") as f64;
    let expected = 100f64.powf(0.9) * 1000.0 * 65536.0;
    assert!(
        (plan - expected).abs() <= expected * 1e-9 + 1.0,
        "plan {plan} expected {expected}"
    );
}

/// The plan of the only household after `days` days, and the model.
fn planned_after(manifest: Manifest, days: u32) -> (i64, Model) {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(days).1, None);
    (whole_of(&model, agent, "plan"), model)
}

#[test]
fn half_a_good_plans_half_a_good_and_one_good_plans_one_good_exactly() {
    // z = 0.5 and z = 1 goods at a price of 10^6 per 1000 milli-goods.
    for (money, goods_q16) in [(500_000_000, 500 * 65536), (1_000_000_000, 1000 * 65536)] {
        let manifest = manifest_with(money, 1_000_000, (9, 10));
        assert_eq!(planned_after(manifest, 1).0, goods_q16, "money {money}");
    }
}

#[test]
fn the_plan_ignores_the_households_need() {
    let mut manifest = manifest_with(100_000_000_000, 1_000_000, (9, 10));
    manifest.initial[0]
        .values
        .retain(|(name, _)| name != "need");
    manifest.initial[0]
        .values
        .push(("need".to_string(), Value::Integer(1).into()));
    let plan = planned_after(manifest, 1).0 as f64;
    let expected = 100f64.powf(0.9) * 1000.0 * 65536.0;
    assert!((plan - expected).abs() <= expected * 1e-9 + 1.0, "{plan}");
}

#[test]
fn the_planned_cost_never_exceeds_the_money() {
    let prices = [1, 999, 1_000_000, 123_456_789];
    // Money as multiples of the price of a good, from under one good to near 2^20 goods.
    let goods_per_money = [(1, 2), (1, 1), (3, 2), (7, 1), (100, 1), (1 << 20, 1)];
    for (price, alpha) in prices.into_iter().flat_map(|p| [(p, (9, 10)), (p, (1, 1))]) {
        for (num, den) in goods_per_money {
            for extra in [-1, 0, 1] {
                if extra == 1 && num == 1 << 20 {
                    continue; // one unit over the limit stops the run
                }
                let money = (i128::from(price) * 1000 * num / den + extra).max(0);
                let Ok(money) = i64::try_from(money) else {
                    continue;
                };
                let (plan, _) = planned_after(manifest_with(money, price, alpha), 1);
                assert!(
                    i128::from(plan) * i128::from(price) * 1000 <= i128::from(money) * 1000 * 65536,
                    "money {money} price {price} plan {plan}"
                );
            }
        }
    }
}

#[test]
fn a_smaller_alpha_plans_less_when_money_buys_many_goods() {
    let plan = |alpha| planned_after(manifest_with(100_000_000_000, 1_000_000, alpha), 1).0;
    assert!(plan((9, 10)) > plan((8, 10)));
}

#[test]
fn money_for_more_than_two_to_the_twenty_goods_stops_the_run_with_an_error() {
    let mut model = Model::start(
        manifest_with(1_100_000_000_000_000, 1_000_000, (9, 10)),
        &catalogue(),
    )
    .unwrap();
    let error = model.step_days(1).1.expect("the run stops with an error");
    assert!(error.contains("2^20"), "{error}");
}

#[test]
fn a_price_of_zero_or_less_plans_nothing_and_counts_each_period_unpriced() {
    for price in [0, -5] {
        let mut manifest = manifest_with(100_000_000_000, price, (9, 10));
        common::change_property(&mut manifest, "household", "price", |p| {
            p.value_type = econlab_kernel::ValueType::Integer {
                min: None,
                max: None,
            };
        });
        manifest.initial[0]
            .values
            .push(("plan".to_string(), Value::Integer(7).into()));
        // Periods start on days 1 and 8.
        let (plan, model) = planned_after(manifest, 8);
        let agent = model.world().entity_ids().next().unwrap();
        assert_eq!(plan, 0, "price {price}");
        assert_eq!(whole_of(&model, agent, "unpriced"), 2, "price {price}");
    }
}

#[test]
fn the_plan_is_set_at_the_start_of_each_period_and_not_on_other_days() {
    let mut manifest = manifest_with(100_000_000_000, 1_000_000, (9, 10));
    manifest.modules.push(common::uses("spend"));
    let mut modules = catalogue();
    modules.push(common::module("spend", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("spend", "demographics", |tick| {
            if tick.number() == 2 {
                let mut tx = tick.begin("spend", None, &[], &[])?;
                let agent = tx.entity_ids().next().unwrap();
                tx.set_property(agent, "money", Value::Integer(1_000_000_000))?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    }));
    let mut model = Model::start(manifest, &modules).unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    let before = {
        assert_eq!(model.step_days(7).1, None);
        whole_of(&model, agent, "plan")
    };
    assert!(before > 1000 * 65536, "{before}");
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(whole_of(&model, agent, "plan"), 1000 * 65536);
}

#[test]
fn two_identical_runs_end_the_same_and_the_money_is_unchanged() {
    let run = || {
        let (_, mut model) = planned_after(manifest_with(100_000_000_000, 1_000_000, (9, 10)), 15);
        let agent = model.world().entity_ids().next().unwrap();
        assert_eq!(whole_of(&model, agent, "money"), 100_000_000_000);
        (
            common::observe(&model),
            format!("{:?}", model.take_events()),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn the_plan_is_in_the_chosen_units_of_price_and_plan() {
    // z = 100 goods both times: (price_unit, plan_unit, money).
    for (price_unit, plan_unit, money) in [(1, 1, 100_000_000), (1000, 10, 100_000_000_000)] {
        let mut manifest = manifest_with(money, 1_000_000, (9, 10));
        for (name, value) in [("price_unit", price_unit), ("plan_unit", plan_unit)] {
            common::set_parameter(
                &mut manifest,
                "planned_spending",
                name,
                Value::Integer(value),
            );
        }
        let plan = planned_after(manifest, 1).0 as f64;
        let expected = 100f64.powf(0.9) * plan_unit as f64 * 65536.0;
        assert!(
            (plan - expected).abs() <= expected * 1e-9 + 1.0,
            "units {price_unit}/{plan_unit}: plan {plan} expected {expected}"
        );
    }
}
