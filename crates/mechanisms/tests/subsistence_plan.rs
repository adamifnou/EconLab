//! `subsistence` with a `plan`: each tick wants its share of the period's plan, whatever is held.

use econlab_kernel::{Period, Value};
use econlab_mechanisms::catalogue;
use econlab_mechanisms::money_village;
use econlab_model::ModuleUse;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::expectations::{whole, whole_of};
use common::{
    bakery, daily, everyones_money, finish, household, module, observe, set_parameter, uses,
    village_of,
};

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
        .extend(["plan", "fixed_plan"].map(|name| whole(name, None)));
    for (name, value) in [
        ("plan", Value::String("plan".to_string())),
        ("fixed_plan", Value::String("fixed_plan".to_string())),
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

/// Why `subsistence` refuses the planned village after `change`, or `None` if it starts.
fn refused_reason(change: impl FnOnce(&mut Manifest)) -> Option<String> {
    let mut manifest = planned_village(1, 0, 63);
    change(&mut manifest);
    match Model::start(manifest, &catalogue()) {
        Ok(_) => None,
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "subsistence", "{reason}");
            Some(reason)
        }
        Err(other) => panic!("expected an install refusal, got {other:?}"),
    }
}

/// Drops one parameter of `subsistence`.
fn without_parameter(manifest: &mut Manifest, name: &str) {
    let module = manifest
        .modules
        .iter_mut()
        .find(|module| module.id == "subsistence")
        .unwrap();
    module.parameters.retain(|(declared, _)| declared != name);
}

#[test]
fn subsistence_refuses_a_plan_with_a_reserve_or_without_its_period_and_the_options_without_a_plan()
{
    // (case, change, words the refusal must name)
    type Change = Box<dyn Fn(&mut Manifest)>;
    let cases: Vec<(&str, Change, &[&str])> = vec![
        (
            "a reserve above 0",
            Box::new(|m| set_parameter(m, "subsistence", "reserve", Value::Integer(2))),
            &["plan", "reserve"],
        ),
        (
            "a per-household reserve",
            Box::new(|m| set_parameter(m, "subsistence", "reserve", Value::String("hours".into()))),
            &["plan", "reserve"],
        ),
        (
            "no plan_period",
            Box::new(|m| without_parameter(m, "plan_period")),
            &["plan_period"],
        ),
        (
            "a plan_period not in the calendar",
            Box::new(|m| {
                set_parameter(
                    m,
                    "subsistence",
                    "plan_period",
                    Value::String("decade".into()),
                )
            }),
            &["plan_period", "decade"],
        ),
        (
            "a plan the household lacks",
            Box::new(|m| set_parameter(m, "subsistence", "plan", Value::String("nosuch".into()))),
            &["nosuch"],
        ),
        (
            "a fixed_plan that is the plan property",
            Box::new(|m| {
                set_parameter(m, "subsistence", "fixed_plan", Value::String("plan".into()))
            }),
            &["fixed_plan", "plan"],
        ),
        (
            "a fixed_plan that is the wanted property",
            Box::new(|m| {
                set_parameter(
                    m,
                    "subsistence",
                    "fixed_plan",
                    Value::String("wanted".into()),
                )
            }),
            &["fixed_plan", "wanted"],
        ),
        (
            "a fixed_plan that is the urgent property",
            Box::new(|m| {
                set_parameter(
                    m,
                    "subsistence",
                    "fixed_plan",
                    Value::String("urgent".into()),
                )
            }),
            &["fixed_plan", "urgent"],
        ),
        (
            "a fixed_plan that is the unmet property",
            Box::new(|m| {
                set_parameter(
                    m,
                    "subsistence",
                    "fixed_plan",
                    Value::String("unmet".into()),
                )
            }),
            &["fixed_plan", "unmet"],
        ),
        (
            "plan_scale without plan",
            Box::new(|m| {
                without_parameter(m, "plan");
                without_parameter(m, "plan_period");
                without_parameter(m, "fixed_plan");
                set_parameter(m, "subsistence", "plan_scale", Value::Integer(1000));
            }),
            &["plan_scale", "plan"],
        ),
        (
            "plan_period without plan",
            Box::new(|m| {
                without_parameter(m, "plan");
                without_parameter(m, "fixed_plan");
            }),
            &["plan_period", "plan"],
        ),
        (
            "no fixed_plan",
            Box::new(|m| without_parameter(m, "fixed_plan")),
            &["fixed_plan"],
        ),
        (
            "fixed_plan without plan",
            Box::new(|m| {
                without_parameter(m, "plan");
                without_parameter(m, "plan_period");
            }),
            &["fixed_plan", "plan"],
        ),
        (
            "a fixed_plan the household lacks",
            Box::new(|m| {
                set_parameter(
                    m,
                    "subsistence",
                    "fixed_plan",
                    Value::String("nosuch".into()),
                )
            }),
            &["nosuch"],
        ),
    ];
    for (case, change, words) in cases {
        let reason = refused_reason(change).unwrap_or_else(|| panic!("{case}: not refused"));
        for word in words {
            assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
        }
    }
}

/// `planned_village` with `random_need` (variation 3) in place of `subsistence`.
fn random_planned_village(need: i64, bread: i64, plan: i64) -> Manifest {
    let mut manifest = planned_village(need, bread, plan);
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "subsistence")
        .unwrap();
    used.id = "random_need".to_string();
    used.version = 1;
    set_parameter(&mut manifest, "random_need", "variation", Value::Integer(3));
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("need_today", None));
    manifest
}

#[test]
fn random_need_with_a_plan_wants_from_the_plan_eats_all_it_holds_and_refuses_a_reserve() {
    let mut model = Model::start(random_planned_village(1, 10, 42), &catalogue()).unwrap();
    let household = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(1).1, None);
    // Holding 10 with a need of 1 to 4: it still wants 2, and it ate all 10 it held.
    assert_eq!(model.world().stock(household, "bread"), Ok(0));
    for tick in 1..=21 {
        assert_eq!(whole_of(&model, household, "wanted"), 2, "tick {tick}");
        assert_eq!(model.step_days(1).1, None);
    }

    let mut manifest = random_planned_village(5, 0, 42);
    set_parameter(&mut manifest, "random_need", "reserve", Value::Integer(2));
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "random_need");
            assert!(
                reason.contains("plan") && reason.contains("reserve"),
                "{reason}"
            );
        }
        other => panic!("expected an install refusal, got {:?}", other.err()),
    }
}

/// The money village (10 households needing 3, a bakery paying wages and selling at 2) where
/// each household holds 200 money and `planned_spending` (at the start of a 21-tick month, price
/// 2 a good, alpha 1) writes the plan `subsistence` reads: 100 goods a month.
fn spending_village(seed: u64) -> Manifest {
    let mut manifest = money_village();
    manifest.seed = seed;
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
        .extend(["price", "plan", "fixed_plan", "unpriced"].map(|name| whole(name, None)));
    manifest.initial[0]
        .values
        .retain(|(name, _)| name != "money");
    for (name, value) in [("money", 200), ("price", 2)] {
        manifest.initial[0]
            .values
            .push((name.to_string(), Value::Integer(value).into()));
    }
    manifest.modules.push(ModuleUse {
        id: "planned_spending".to_string(),
        version: 1,
        parameters: vec![],
    });
    let text = |name: &str| Value::String(name.to_string());
    for (module, name, value) in [
        ("planned_spending", "agent", text("household")),
        ("planned_spending", "money", text("money")),
        ("planned_spending", "price", text("price")),
        ("planned_spending", "plan", text("plan")),
        ("planned_spending", "unpriced", text("unpriced")),
        ("planned_spending", "every", text("month")),
        ("planned_spending", "at", text("start")),
        ("planned_spending", "alpha_num", Value::Integer(1)),
        ("planned_spending", "alpha_den", Value::Integer(1)),
        ("planned_spending", "price_unit", Value::Integer(1)),
        ("planned_spending", "plan_unit", Value::Integer(1)),
        ("subsistence", "plan", text("plan")),
        ("subsistence", "fixed_plan", text("fixed_plan")),
        ("subsistence", "plan_period", text("month")),
        // One good is plan_unit * 65536 sub-units.
        ("subsistence", "plan_scale", Value::Integer(65536)),
    ] {
        set_parameter(&mut manifest, module, name, value);
    }
    manifest
}

#[test]
fn a_village_spending_from_planned_spending_wants_the_plan_conserves_and_repeats_by_seed() {
    let run = |seed| {
        let mut model = Model::start(spending_village(seed), &catalogue()).unwrap();
        let households: Vec<_> = model.world().entity_ids().take(10).collect();
        let money: i64 = everyones_money(model.world()).iter().sum();
        let mut first_month = vec![vec![]; 10];
        let mut plans = vec![];
        for tick in 0..63 {
            assert_eq!(model.step_days(1).1, None, "tick {tick}");
            assert_eq!(model.world().check_stocks(), Ok(()), "tick {tick}");
            assert_eq!(everyones_money(model.world()).iter().sum::<i64>(), money);
            if tick == 0 {
                plans = households
                    .iter()
                    .map(|id| whole_of(&model, *id, "plan"))
                    .collect();
            }
            if tick < 21 {
                for (at, id) in households.iter().enumerate() {
                    first_month[at].push(whole_of(&model, *id, "wanted"));
                }
            }
        }
        (observe(&model), model.take_events(), first_month, plans)
    };
    let first = run(1);
    // Each plan is about 100 goods (200 money at 2 a good, plus the day's wage); the month's wants
    // are the plan in whole goods, more than the need of 3 a day (63).
    for (month, plan) in first.2.iter().zip(&first.3) {
        let goods = plan / 65536;
        assert!(goods >= 100, "{plan}");
        assert!(
            [goods, goods + 1].contains(&month.iter().sum::<i64>()),
            "{month:?} {plan}"
        );
        assert!(month.iter().all(|w| *w == 4 || *w == 5), "{month:?}");
    }
    assert_eq!(first, run(1));
}

#[test]
fn the_descriptions_of_subsistence_and_random_need_state_the_plan_rule_and_the_unit_note() {
    let catalogue = catalogue();
    let describe = |id: &str| {
        &catalogue
            .iter()
            .find(|module| module.id == id)
            .unwrap()
            .description
    };
    let d = describe("subsistence");
    // (field, text, substrings it must contain)
    let checks: [(&str, &str, &[&str]); 5] = [
        (
            "inputs",
            &d.inputs,
            &["`plan`", "`plan_scale`", "`plan_period`"],
        ),
        (
            "rule",
            &d.rule,
            &[
                "floor",
                "(d+1)",
                "not subtracted",
                "everything it holds",
                "urgent",
            ],
        ),
        (
            "randomness",
            &d.randomness,
            &["`plan`", "household", "first tick"],
        ),
        ("failure", &d.failure, &["reserve", "`plan_period`"]),
        (
            "constraints",
            &d.constraints,
            &[
                "not neutral",
                "z^(alpha-1)",
                "A11",
                "`planned_spending`",
                "`at`",
            ],
        ),
    ];
    for (field, text, words) in checks {
        for word in words {
            assert!(
                text.contains(word),
                "subsistence {field} lacks {word:?}: {text}"
            );
        }
    }
    assert!(
        !d.randomness.contains("no random streams"),
        "{}",
        d.randomness
    );

    let r = describe("random_need");
    let options = format!("{} {}", r.inputs, r.rule);
    for word in ["`plan`", "`plan_scale`", "`plan_period`"] {
        assert!(
            options.contains(word),
            "random_need lacks {word:?}: {options}"
        );
    }
    assert!(r.randomness.contains("`plan`"), "{}", r.randomness);
}

fn install_bump(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("bump", "policy", |tick| {
        if tick.number() == 2 {
            let household = tick.entity_ids().next().unwrap();
            let mut tx = tick.begin("bump", None, &[], &[])?;
            tx.set_property(household, "plan", Value::Integer(63))?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn the_plan_is_copied_into_fixed_plan_on_the_periods_first_tick_and_a_change_waits_for_the_next_period()
 {
    let mut manifest = planned_village(1, 0, 42);
    manifest.modules.push(uses("bump"));
    let mut modules = catalogue();
    modules.push(module("bump", vec![], vec![], vec![], install_bump));
    let mut model = Model::start(manifest, &modules).unwrap();
    let household = model.world().entity_ids().next().unwrap();
    let mut month = vec![];
    for tick in 1..=21 {
        assert_eq!(model.step_days(1).1, None, "tick {tick}");
        month.push(whole_of(&model, household, "wanted"));
        assert_eq!(whole_of(&model, household, "fixed_plan"), 42, "tick {tick}");
        let plan = if tick == 1 { 42 } else { 63 };
        assert_eq!(whole_of(&model, household, "plan"), plan, "tick {tick}");
    }
    // Raised to 63 on tick 2, the plan changes nothing for the rest of the month.
    assert_eq!(month, [2; 21]);
    // The next month's first tick copies 63: 3 goods a day.
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(whole_of(&model, household, "fixed_plan"), 63);
    assert_eq!(whole_of(&model, household, "wanted"), 3);
}

#[test]
fn random_need_refuses_a_fixed_plan_that_is_its_need_today_property() {
    let mut manifest = random_planned_village(1, 0, 42);
    set_parameter(
        &mut manifest,
        "random_need",
        "fixed_plan",
        Value::String("need_today".into()),
    );
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "random_need");
            assert!(
                reason.contains("fixed_plan") && reason.contains("need_today"),
                "{reason}"
            );
        }
        other => panic!("expected an install refusal, got {:?}", other.err()),
    }
}
