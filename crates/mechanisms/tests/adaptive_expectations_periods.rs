//! `adaptive_expectations` with `every` and `sum`: it updates once a period, from the period's total.

use econlab_kernel::{Period, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Setup};

mod common;
use common::expectations::{manifest_of, whole, whole_of};
use common::{Installed, daily, finish, module, set_parameter, uses};

/// One household observing `observed`, expecting `expected` (hundredths), at this speed, with a
/// 21-tick `month`, `every: month` and `sum` kept in `total`; `at` is set only if given.
fn monthly(observed: i64, expected: i64, speed: i64, at: Option<&str>) -> Manifest {
    let mut manifest = manifest_of(&[(observed, expected, speed)]);
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("total", None));
    let mut parameters = vec![("every", "month"), ("sum", "total")];
    parameters.extend(at.map(|at| ("at", at)));
    for (name, value) in parameters {
        set_parameter(
            &mut manifest,
            "adaptive_expectations",
            name,
            Value::String(value.to_string()),
        );
    }
    manifest
}

#[test]
fn every_month_with_a_sum_the_expectation_updates_on_the_last_tick_from_the_months_total() {
    // Observed 2 each day, speed 100, starting expectation 0, month of 21 ticks, at defaulting to end.
    let mut model = Model::start(monthly(2, 0, 100, None), &catalogue()).unwrap();
    let id = model.world().entity_ids().next().unwrap();
    for tick in 1..=41 {
        assert_eq!(model.step(), Ok(tick));
        // Ticks 1-20 hold 0; tick 21 sees 21 x 2 = 42, i.e. 4200 hundredths; 22-41 hold it.
        let expected = if tick < 21 { 0 } else { 4_200 };
        assert_eq!(whole_of(&model, id, "expected"), expected, "tick {tick}");
    }
}

#[test]
fn a_speed_of_half_moves_the_expectation_half_way_to_the_months_total_on_the_last_tick() {
    // The total is 42 (4200 hundredths) from 0, so 50% of the way is 2100.
    let mut model = Model::start(monthly(2, 0, 50, None), &catalogue()).unwrap();
    let id = model.world().entity_ids().next().unwrap();
    for tick in 1..=21 {
        assert_eq!(model.step(), Ok(tick));
        let expected = if tick < 21 { 0 } else { 2_100 };
        assert_eq!(whole_of(&model, id, "expected"), expected, "tick {tick}");
    }
}

// On day 22, before the information phase: makes the household observe 5 instead of 2.
fn install_observe_five_from_day_22(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("change", "demographics", |tick| {
        if tick.number() == 22 {
            let id = tick.entity_ids().next().unwrap();
            let mut tx = tick.begin("change", None, &[], &[])?;
            tx.set_property(id, "observed", Value::Integer(5))?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn every_month_at_start_the_update_runs_before_the_tick_is_counted_from_the_months_before() {
    // Starts expecting 5.00 (500). Observed 2 on ticks 1-21 (total 42), 5 from tick 22. With at
    // start, tick 1 has no finished month and changes nothing; tick 22 uses ticks 1-21 only, so
    // 4200 at speed 100 (counting its own 5 would give 4700).
    let mut manifest = monthly(2, 500, 100, Some("start"));
    manifest.modules.push(uses("change"));
    let mut modules = catalogue();
    modules.push(module(
        "change",
        vec![],
        vec![],
        vec![],
        install_observe_five_from_day_22,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let id = model.world().entity_ids().next().unwrap();
    for tick in 1..=22 {
        assert_eq!(model.step(), Ok(tick));
        let expected = if tick < 22 { 500 } else { 4_200 };
        assert_eq!(whole_of(&model, id, "expected"), expected, "tick {tick}");
    }
}

#[test]
fn a_sum_that_would_overflow_stops_the_run_with_an_error_on_that_tick() {
    // The sum starts one below the largest whole number; the first day's observation of 2 passes it.
    let mut manifest = monthly(2, 0, 100, None);
    manifest.initial[0]
        .values
        .push(("total".to_string(), Value::Integer(i64::MAX - 1).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let (days, failure) = model.step_days(1);
    assert!(failure.is_some(), "days run: {days:?}");
}

// Every day before the information phase: the household observes 1 + 3 x (tick mod 7).
fn install_varying_observations(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("vary", "demographics", |tick| {
        let id = tick.entity_ids().next().unwrap();
        let seen = 1 + 3 * (tick.number() % 7) as i64;
        let mut tx = tick.begin("vary", None, &[], &[])?;
        tx.set_property(id, "observed", Value::Integer(seen))?;
        finish(tx)
    }));
    Ok(())
}

#[test]
fn a_run_saved_and_loaded_in_the_middle_of_a_month_matches_an_uninterrupted_one_every_tick() {
    // Speed 7 from 10001 leaves a carry; observations vary by tick; the save is on tick 10 of 21.
    let mut modules = catalogue();
    modules.push(module(
        "vary",
        vec![],
        vec![],
        vec![],
        install_varying_observations,
    ));
    for at in [None, Some("start")] {
        let start = || {
            let mut manifest = monthly(2, 10_001, 7, at);
            manifest.modules.push(uses("vary"));
            Model::start(manifest, &modules).unwrap()
        };
        let state = |model: &Model| {
            let id = model.world().entity_ids().next().unwrap();
            ["expected", "carry", "total"].map(|name| whole_of(model, id, name))
        };
        let mut whole_run = start();
        let mut model = start();
        for tick in 1..=10 {
            assert_eq!(whole_run.step(), Ok(tick));
            assert_eq!(model.step(), Ok(tick));
        }
        let mut loaded = Model::load(&model.save().unwrap(), &modules).unwrap();
        assert_eq!(state(&loaded), state(&whole_run), "at {at:?}, loaded");
        let mut carries = false;
        for tick in 11..=45 {
            assert_eq!(whole_run.step(), Ok(tick));
            assert_eq!(loaded.step(), Ok(tick));
            assert_eq!(state(&loaded), state(&whole_run), "at {at:?}, tick {tick}");
            carries |= state(&loaded)[1] > 0;
        }
        assert!(carries, "at {at:?}: the carry was never above 0");
    }
}
