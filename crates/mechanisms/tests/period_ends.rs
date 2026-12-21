//! A policy that runs every period can run on the period's first or last tick (`at`).

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Module};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::population::{home, person, row, spec};
use common::{holders, market_modules, policy, set_parameter, world_of};

/// The ticks from 1 to `last` on which the model records an event of `kind`.
fn ticks_with(manifest: Manifest, modules: &[Module], kind: &str, last: u64) -> Vec<u64> {
    let mut model = Model::start(manifest, modules).unwrap();
    model.take_events();
    let mut ticks = vec![];
    for tick in 1..=last {
        assert_eq!(model.step(), Ok(tick));
        ticks.extend(
            model
                .take_events()
                .iter()
                .filter(|e| e.info.kind == kind)
                .map(|e| e.info.tick),
        );
    }
    ticks
}

/// Lets `at` be set, or left out, on the module's `every` parameter.
fn at_given(manifest: &mut Manifest, module: &str, at: Option<&str>) {
    if let Some(at) = at {
        set_parameter(manifest, module, "at", Value::String(at.to_string()));
    }
}

/// `issued_money` every `month` of 21 ticks, with `at` set to the given text, or left out.
fn issuing_monthly(at: Option<&str>) -> Manifest {
    let mut manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", 4, "month"),
    );
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    if let Some(at) = at {
        set_parameter(
            &mut manifest,
            "issued_money",
            "at",
            Value::String(at.to_string()),
        );
    }
    manifest
}

#[test]
fn a_policy_every_month_runs_on_the_first_or_last_tick_of_it_as_at_says() {
    for (at, expected) in [
        (Some("start"), [1, 22, 43]),
        (Some("end"), [21, 42, 63]),
        (None, [21, 42, 63]),
    ] {
        assert_eq!(
            ticks_with(issuing_monthly(at), &catalogue(), "issue", 63),
            expected,
            "at {at:?}"
        );
    }
}

/// `business` every `month` of 21 ticks. The household holds 1,000 and the stake is 1, and a
/// founding chance of 100,000 in 100,000 never loses the draw, so every run founds a business.
fn founding_monthly(at: Option<&str>) -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 0,
        bread: 0,
        capital: 0,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    manifest.initial[0].values = vec![("money".to_string(), Value::Integer(1_000).into())];
    set_parameter(
        &mut manifest,
        "business",
        "founding",
        Value::Integer(100_000),
    );
    set_parameter(
        &mut manifest,
        "business",
        "every",
        Value::String("month".to_string()),
    );
    at_given(&mut manifest, "business", at);
    manifest
}

#[test]
fn a_business_every_month_runs_on_the_first_or_last_tick_of_it_as_at_says() {
    for (at, expected) in [
        (Some("start"), [1, 22, 43]),
        (Some("end"), [21, 42, 63]),
        (None, [21, 42, 63]),
    ] {
        assert_eq!(
            ticks_with(founding_monthly(at), &market_modules(), "found", 63),
            expected,
            "at {at:?}"
        );
    }
}

/// `population` every `month` of 21 ticks, and a year of one month, so that a birth chance of
/// 100,000 is certain at every run. The one person has a child at each run (and so do the
/// children, so a run may record several births).
fn births_monthly(at: Option<&str>) -> Manifest {
    let mut world = spec();
    world.year = "month".to_string();
    world.rows = vec![row(0, 100_000, 0, 2, 0)];
    world.homes = vec![home(0, 0)];
    world.people = vec![person(0, Some(0))];
    let mut manifest = world.manifest();
    for period in &mut manifest.calendar.periods {
        if period.name == "month" {
            period.ticks = 21;
        }
    }
    at_given(&mut manifest, "population", at);
    manifest
}

#[test]
fn a_population_every_month_runs_on_the_first_or_last_tick_of_it_as_at_says() {
    for (at, expected) in [
        (Some("start"), [1, 22, 43]),
        (Some("end"), [21, 42, 63]),
        (None, [21, 42, 63]),
    ] {
        let mut ticks = ticks_with(births_monthly(at), &catalogue(), "birth", 63);
        ticks.dedup();
        assert_eq!(ticks, expected, "at {at:?}");
    }
}

#[test]
fn an_at_that_is_not_start_or_end_is_refused_naming_it_even_every_day() {
    type World = (&'static str, fn(Option<&str>) -> Manifest);
    let worlds: [World; 3] = [
        ("issued_money", issuing_monthly),
        ("business", founding_monthly),
        ("population", births_monthly),
    ];
    let mut accepted = vec![];
    for (module, world) in worlds {
        for every in ["month", "day"] {
            for at in ["middle", "Start", "END", ""] {
                let mut manifest = world(Some(at));
                set_parameter(&mut manifest, module, "every", Value::String(every.into()));
                match Model::start(manifest, &market_modules()).map(|_| ()) {
                    Err(econlab_model::ManifestError::Install { module: m, reason })
                        if m == module && reason.contains(at) => {}
                    other => accepted.push(format!("{module} every {every} at {at:?}: {other:?}")),
                }
            }
        }
    }
    assert!(accepted.is_empty(), "{}", accepted.join("\n"));
}

#[test]
fn a_period_of_one_tick_ignores_at() {
    type World = (&'static str, &'static str, fn(Option<&str>) -> Manifest);
    let worlds: [World; 3] = [
        ("issued_money", "issue", issuing_monthly),
        ("business", "found", founding_monthly),
        ("population", "birth", births_monthly),
    ];
    let every_tick: Vec<u64> = (1..=5).collect();
    for (module, kind, world) in worlds {
        for every in ["day", "solo"] {
            for at in [None, Some("start"), Some("end")] {
                let mut manifest = world(at);
                manifest.calendar.periods.push(econlab_kernel::Period {
                    name: "solo".to_string(),
                    ticks: 1,
                });
                let name = || Value::String(every.to_string());
                set_parameter(&mut manifest, module, "every", name());
                if module == "population" {
                    // One run a year, so that a birth chance of 100,000 stays certain.
                    set_parameter(&mut manifest, module, "year", name());
                }
                let mut ticks = ticks_with(manifest, &market_modules(), kind, 5);
                ticks.dedup();
                assert_eq!(ticks, every_tick, "{module} every {every} at {at:?}");
            }
        }
    }
}

#[test]
fn a_run_saved_on_tick_10_and_loaded_goes_on_as_an_uninterrupted_run_does() {
    type World = (&'static str, &'static str, fn(Option<&str>) -> Manifest);
    let worlds: [World; 3] = [
        ("issued_money", "issue", issuing_monthly),
        ("business", "found", founding_monthly),
        ("population", "birth", births_monthly),
    ];
    let modules = market_modules();
    for (module, kind, world) in worlds {
        for at in [Some("start"), None] {
            let context = format!("{module} at {at:?}");
            let mut straight = Model::start(world(at), &modules).unwrap();
            let mut resumed = Model::start(world(at), &modules).unwrap();
            for _ in 0..10 {
                straight.step().unwrap();
                resumed.step().unwrap();
            }
            let mut resumed = Model::load(&resumed.save().unwrap(), &modules).unwrap();
            let wanted = at.map_or(Value::Null, |at| Value::String(at.to_string()));
            let used = resumed.manifest().modules.iter().find(|m| m.id == module);
            assert!(
                used.unwrap()
                    .parameters
                    .contains(&("at".to_string(), wanted)),
                "{context}: the loaded manifest lost `at`"
            );
            straight.take_events();
            let mut runs = vec![];
            for tick in 11..=63 {
                assert_eq!(straight.step(), Ok(tick), "{context}");
                assert_eq!(resumed.step(), Ok(tick), "{context}");
                let (ours, theirs) = (straight.take_events(), resumed.take_events());
                assert_eq!(ours, theirs, "{context}, tick {tick}");
                if ours.iter().any(|e| e.info.kind == kind) {
                    runs.push(tick);
                }
            }
            let expected: [u64; 2] = if at.is_some() { [22, 43] } else { [21, 42] };
            assert!(runs.starts_with(&expected), "{context}: runs {runs:?}");
            assert_eq!(resumed.save(), straight.save(), "{context}");
        }
    }
}
