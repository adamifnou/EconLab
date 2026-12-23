//! The module `reservation_wage`: a jobless worker lowers its reservation wage; a better income raises it.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::employment::{MONTH, Worker, employment_manifest};
use common::population::id;
use common::{number, uses};

/// Firm 0 (wage `wage`, money 1000) and worker 1 (reservation wage `omega`, linked to the firm
/// if `employed`), with `reservation_wage` cutting by `cut_pct` percent each month.
fn world(wage: i64, omega: i64, cut_pct: i64, employed: bool) -> Manifest {
    let worker = Worker {
        hours: 8,
        employer: employed.then_some(0),
    };
    let mut manifest = employment_manifest(wage, 1_000, &[worker]);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "worker")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "reservation_wage".to_string();
    kind.properties.push(property);
    manifest.initial[1]
        .values
        .push(("reservation_wage".to_string(), Value::Integer(omega).into()));
    let mut module = uses("reservation_wage");
    module.parameters = vec![
        ("worker".to_string(), Value::String("worker".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("cut_pct".to_string(), Value::Integer(cut_pct)),
    ];
    manifest.modules.push(module);
    manifest
}

/// The worker's reservation wage after each of `months` months.
fn after_months(manifest: Manifest, months: u64) -> Vec<i64> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    (0..months)
        .map(|_| {
            for _ in 0..MONTH {
                model.step().unwrap();
            }
            number(model.world(), id(1), "reservation_wage")
        })
        .collect()
}

#[test]
fn a_worker_with_no_employer_cuts_its_reservation_wage_by_kappa_each_month() {
    // Worker 1 has no employer, reservation wage 100, κ = 10%: 100 -> 90 -> 81.
    assert_eq!(after_months(world(60, 100, 10, false), 2), [90, 81]);
}

#[test]
fn a_jobless_reservation_wage_never_falls_below_1() {
    assert_eq!(after_months(world(60, 1, 10, false), 2), [1, 1]);
    assert_eq!(after_months(world(60, 5, 100, false), 1), [1]);
}

#[test]
fn an_employed_worker_raises_its_reservation_wage_to_its_income_but_never_lowers_it() {
    // Linked all month at wage 60, the income is 60.
    assert_eq!(after_months(world(60, 50, 10, true), 1), [60]);
    assert_eq!(after_months(world(60, 70, 10, true), 1), [70]);
}

/// Links worker 1 to firm 0 on tick 2, so it is jobless for 1 tick of the month and linked for 20.
fn install_linker(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("link", "policy", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("link", None, &[], &[])?;
            tx.set_property(id(1), "employer", Value::Reference(id(0)))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// The reservation wage after one month for a worker linked on tick 2, at this firm wage.
fn after_a_month_linked_late(wage: i64) -> i64 {
    let mut manifest = world(wage, 100, 10, false);
    manifest.modules.push(uses("linker"));
    let mut modules = catalogue();
    modules.push(common::module(
        "linker",
        vec![],
        vec![],
        vec![],
        install_linker,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 0..MONTH {
        model.step().unwrap();
    }
    number(model.world(), id(1), "reservation_wage")
}

#[test]
fn a_worker_jobless_for_one_tick_is_cut_if_its_income_is_below_it_and_raised_if_above() {
    // Wage 42 over 20 of 21 ticks is income 40, below 100 and jobless: 90. Wage 126 is 120: raised.
    assert_eq!(after_a_month_linked_late(42), 90);
    assert_eq!(after_a_month_linked_late(126), 120);
}

/// What each tick looked like: the world and the events.
fn history(model: &mut Model, from: u64, to: u64) -> Vec<(Vec<String>, String)> {
    (from..=to)
        .map(|tick| {
            assert_eq!(model.step(), Ok(tick));
            (common::observe(model), format!("{:?}", model.take_events()))
        })
        .collect()
}

fn two_months() -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = world(42, 100, 10, false);
    manifest.modules.push(uses("linker"));
    let mut modules = catalogue();
    modules.push(common::module(
        "linker",
        vec![],
        vec![],
        vec![],
        install_linker,
    ));
    (manifest, modules)
}

#[test]
fn two_runs_with_the_same_seed_are_identical() {
    let (manifest, modules) = two_months();
    let mut first = Model::start(manifest.clone(), &modules).unwrap();
    let mut second = Model::start(manifest, &modules).unwrap();
    assert_eq!(
        history(&mut first, 1, 2 * MONTH),
        history(&mut second, 1, 2 * MONTH)
    );
}

#[test]
fn a_checkpoint_mid_month_resumed_matches_the_uninterrupted_run() {
    let (manifest, modules) = two_months();
    let mut whole = Model::start(manifest.clone(), &modules).unwrap();
    let expected = history(&mut whole, 1, 2 * MONTH);
    let mut model = Model::start(manifest, &modules).unwrap();
    history(&mut model, 1, 10);
    let mut resumed = Model::load(&model.save().unwrap(), &modules).unwrap();
    assert_eq!(history(&mut resumed, 11, 2 * MONTH), expected[10..]);
}

/// The reason `reservation_wage` refused to install, for a manifest it must refuse.
fn refusal(manifest: Manifest) -> String {
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "reservation_wage");
            reason
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn reservation_wage_refuses_a_cut_over_100_percent() {
    let reason = refusal(world(60, 100, 101, false));
    assert!(reason.contains("cut_pct"), "{reason}");
}

#[test]
fn reservation_wage_refuses_to_run_at_the_start_of_the_period() {
    let mut manifest = world(60, 100, 10, false);
    common::set_parameter(
        &mut manifest,
        "reservation_wage",
        "at",
        Value::String("start".to_string()),
    );
    let reason = refusal(manifest);
    assert!(reason.contains("start"), "{reason}");
}

#[test]
fn reservation_wage_refuses_a_worker_type_without_the_property() {
    let mut manifest = world(60, 100, 10, false);
    manifest.initial[1]
        .values
        .retain(|(name, _)| name != "reservation_wage");
    common::without_property(&mut manifest, "worker", "reservation_wage");
    let reason = refusal(manifest);
    assert!(reason.contains("reservation_wage"), "{reason}");
}
