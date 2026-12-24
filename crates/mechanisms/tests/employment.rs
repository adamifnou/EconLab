//! The module `employment`: one employer per worker, daily labour, wages paid each period.

use econlab_kernel::{Change, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::{Worker, employment_manifest};
use common::population::id;

/// The labour the entity (by number) gained in these events: created on it or transferred in,
/// less what was removed or transferred out.
fn labour_gained(events: &[econlab_kernel::Event], number: u64) -> i64 {
    let me = id(number);
    events
        .iter()
        .flat_map(|event| event.changes.iter())
        .map(|change| match change {
            Change::Added {
                entity,
                resource,
                amount,
            } if *entity == me && resource == "labour" => *amount,
            Change::Removed {
                entity,
                resource,
                amount,
            } if *entity == me && resource == "labour" => -*amount,
            Change::Transferred {
                to,
                resource,
                amount,
                ..
            } if *to == me && resource == "labour" => *amount,
            Change::Transferred {
                from,
                resource,
                amount,
                ..
            } if *from == me && resource == "labour" => -*amount,
            _ => 0,
        })
        .sum()
}

#[test]
fn an_employed_workers_hours_reach_the_employer_each_tick_and_an_unemployed_worker_supplies_none() {
    // Firm 0; worker 1 (8 hours) and worker 2 (5 hours) work for it; worker 3 (7 hours) has no employer.
    let workers = [
        Worker {
            hours: 8,
            employer: Some(0),
        },
        Worker {
            hours: 5,
            employer: Some(0),
        },
        Worker {
            hours: 7,
            employer: None,
        },
    ];
    let mut model = Model::start(employment_manifest(60, 1_000, &workers), &catalogue()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
        let events = model.take_events();
        assert_eq!(labour_gained(&events, 0), 13);
        assert_eq!(labour_gained(&events, 3), 0);
    }
}

fn number(model: &Model, entity: u64, name: &str) -> i64 {
    common::number(model.world(), id(entity), name)
}

fn flag(model: &Model, entity: u64, name: &str) -> bool {
    model.world().property(id(entity), name).unwrap() == econlab_kernel::Value::Boolean(true)
}

#[test]
fn employed_workers_are_paid_the_wage_on_the_months_last_tick_only() {
    // Firm 0 (wage 60, money 1000); workers 1 and 2 employed, worker 3 not.
    let workers = [
        Worker {
            hours: 8,
            employer: Some(0),
        },
        Worker {
            hours: 8,
            employer: Some(0),
        },
        Worker {
            hours: 8,
            employer: None,
        },
    ];
    let mut model = Model::start(employment_manifest(60, 1_000, &workers), &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
        assert_eq!([1, 2, 3].map(|w| number(&model, w, "money")), [0, 0, 0]);
    }
    model.step().unwrap();
    assert_eq!([1, 2, 3].map(|w| number(&model, w, "money")), [60, 60, 0]);
    assert_eq!(number(&model, 0, "money"), 880);
    assert_eq!([1, 2, 3].map(|w| number(&model, w, "income")), [60, 60, 0]);
    assert_eq!(
        [1, 2, 3].map(|w| flag(&model, w, "jobless")),
        [false, false, true]
    );
}

fn install_linker(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("link", "policy", |tick| {
        if tick.number() == 15 {
            let mut tx = tick.begin("link", None, &[], &[])?;
            tx.set_property(id(1), "employer", Value::Reference(id(0)))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_worker_linked_for_7_of_21_ticks_at_wage_60_is_paid_20() {
    // Worker 1 has no employer until it is linked on tick 15, so it is linked on ticks 15 to 21.
    let workers = [Worker {
        hours: 8,
        employer: None,
    }];
    let mut manifest = employment_manifest(60, 1_000, &workers);
    manifest.modules.push(common::uses("linker"));
    let linker = common::module("linker", vec![], vec![], vec![], install_linker);
    let mut modules = catalogue();
    modules.push(linker);
    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 0..21 {
        model.step().unwrap();
    }
    assert_eq!(number(&model, 1, "money"), 20);
    assert_eq!(number(&model, 1, "income"), 20);
    assert!(flag(&model, 1, "jobless"));
}

fn two_linked(money: i64) -> Model {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let manifest = employment_manifest(60, money, &[worker(), worker()]);
    Model::start(manifest, &catalogue()).unwrap()
}

/// The (before, after) of the firm's `wage` in each `wage_cut` event of the last tick.
fn wage_cuts(model: &mut Model) -> Vec<(Value, Value)> {
    model
        .take_events()
        .iter()
        .filter(|event| event.info.kind == "wage_cut")
        .flat_map(|event| event.changes.iter())
        .filter_map(|change| match change {
            Change::Property {
                entity,
                name,
                before,
                after,
            } if *entity == id(0) && name == "wage" => Some((before.clone(), after.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_firm_with_50_and_two_workers_at_wage_60_pays_25_each_and_cuts_its_wage_to_25() {
    let mut model = two_linked(50);
    for _ in 0..20 {
        model.step().unwrap();
    }
    model.take_events();
    model.step().unwrap();
    assert_eq!([1, 2].map(|w| number(&model, w, "money")), [25, 25]);
    assert_eq!(number(&model, 0, "money"), 0);
    assert_eq!(number(&model, 0, "wage"), 25);
    assert_eq!(
        wage_cuts(&mut model),
        [(Value::Integer(60), Value::Integer(25))]
    );
}

#[test]
fn a_firm_with_1_and_two_workers_at_wage_60_pays_0_each_keeps_1_and_posts_a_wage_of_1() {
    let mut model = two_linked(1);
    for _ in 0..21 {
        model.step().unwrap();
    }
    assert_eq!([1, 2].map(|w| number(&model, w, "money")), [0, 0]);
    assert_eq!(number(&model, 0, "money"), 1);
    assert_eq!(number(&model, 0, "wage"), 1);
}

/// Two linked workers, firm money 50 and wage 60, with `cut` set to this; 21 ticks run, so the
/// cut has just happened. Events of the last tick are kept.
fn on_the_cut_tick(cut: &str) -> Model {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let mut manifest = employment_manifest(60, 50, &[worker(), worker()]);
    common::set_parameter(
        &mut manifest,
        "employment",
        "cut",
        Value::String(cut.to_string()),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
    }
    model.take_events();
    model.step().unwrap();
    model
}

#[test]
fn with_cut_period_the_cut_pays_the_scaled_dues_and_records_60_to_25_but_the_wage_stays_60() {
    let mut model = on_the_cut_tick("period");
    assert_eq!([1, 2].map(|w| number(&model, w, "money")), [25, 25]);
    assert_eq!(
        wage_cuts(&mut model)[0],
        (Value::Integer(60), Value::Integer(25))
    );
    assert_eq!(number(&model, 0, "wage"), 60);
    model.step().unwrap();
    assert_eq!(number(&model, 0, "wage"), 60);
}

#[test]
fn with_cut_lasting_the_wage_stays_25_in_the_next_period() {
    let mut model = on_the_cut_tick("lasting");
    assert_eq!(number(&model, 0, "wage"), 25);
    model.step().unwrap();
    assert_eq!(number(&model, 0, "wage"), 25);
}

fn install_late_linker(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("link", "policy", |tick| {
        if tick.number() == 3 {
            let mut tx = tick.begin("link", None, &[], &[])?;
            tx.set_property(id(3), "employer", Value::Reference(id(0)))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_firms_employees_equals_its_linked_workers_after_each_tick() {
    // Workers 1 and 2 are linked from the start; worker 3 is linked on tick 3.
    let worker = |employer| Worker { hours: 8, employer };
    let workers = [worker(Some(0)), worker(Some(0)), worker(None)];
    let mut manifest = employment_manifest(60, 1_000, &workers);
    manifest.modules.push(common::uses("late_linker"));
    let mut modules = catalogue();
    modules.push(common::module(
        "late_linker",
        vec![],
        vec![],
        vec![],
        install_late_linker,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let mut seen = vec![];
    for _ in 0..4 {
        model.step().unwrap();
        seen.push(number(&model, 0, "employees"));
    }
    assert_eq!(seen, [2, 2, 3, 3]);
}

fn install_closer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("close", "settlement", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("close", None, &[], &[])?;
            tx.set_status(id(0), econlab_kernel::Status::Inactive)?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

fn employer(model: &Model, worker: u64) -> Value {
    model.world().property(id(worker), "employer").unwrap()
}

#[test]
fn a_link_to_a_closed_firm_is_cut_by_the_next_tick() {
    // Worker 1 works for firm 0, which a test module closes on tick 2.
    let mut manifest = employment_manifest(
        60,
        1_000,
        &[Worker {
            hours: 8,
            employer: Some(0),
        }],
    );
    manifest.modules.push(common::uses("closer"));
    let mut modules = catalogue();
    modules.push(common::module(
        "closer",
        vec![],
        vec![],
        vec![],
        install_closer,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    model.step().unwrap();
    assert_eq!(employer(&model, 1), Value::Reference(id(0)));
    // The firm closes at the end of tick 2; the link is cut by tick 3.
    model.step().unwrap();
    assert_eq!(employer(&model, 1), Value::Reference(id(0)));
    model.step().unwrap();
    assert_eq!(employer(&model, 1), Value::Null);
}

#[test]
fn a_link_to_something_that_is_not_a_firm_is_cut_on_the_first_tick() {
    // Worker 2 is linked to worker 1.
    let worker = |employer| Worker { hours: 8, employer };
    let workers = [worker(None), worker(Some(1))];
    let mut model = Model::start(employment_manifest(60, 1_000, &workers), &catalogue()).unwrap();
    model.step().unwrap();
    assert_eq!(employer(&model, 2), Value::Null);
}

#[test]
fn employment_is_refused_beside_posted_prices_naming_both_modules() {
    let mut manifest = employment_manifest(60, 1_000, &[]);
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let mut prices = common::uses("posted_prices");
    prices.parameters = vec![
        text("household", "worker"),
        text("producer", "firm"),
        text("labour", "labour"),
        text("good", "bread"),
        text("money", "money"),
        ("wage".to_string(), Value::Integer(1)),
        ("price".to_string(), Value::Integer(2)),
    ];
    manifest.modules.insert(0, common::uses("demand_stub"));
    manifest.modules.push(prices);
    let mut modules = catalogue();
    modules.push(common::demand_stub(2));
    let refused = Model::start(manifest, &modules).err().unwrap();
    assert!(
        matches!(refused, econlab_model::ManifestError::Conflict { .. }),
        "{refused:?}"
    );
    let message = refused.to_string();
    assert!(
        message.contains("employment") && message.contains("posted_prices"),
        "{message}"
    );
}

const TWO_MONTHS: u64 = 42;

/// A firm with 50 and a wage of 60 that cannot pay; worker 2 is linked throughout, worker 1 is
/// linked on tick 15 (so for the second month's 21 ticks and 7 of the first's).
fn two_months() -> (econlab_model::Manifest, Vec<econlab_model::Module>) {
    let worker = |employer| Worker { hours: 8, employer };
    let mut manifest = employment_manifest(60, 50, &[worker(None), worker(Some(0))]);
    manifest.modules.push(common::uses("linker"));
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

fn total_money(model: &Model) -> i64 {
    (0..3).map(|entity| number(model, entity, "money")).sum()
}

#[test]
fn money_and_labour_are_conserved_over_two_months() {
    let (manifest, modules) = two_months();
    let mut model = Model::start(manifest, &modules).unwrap();
    let (mut created, mut delivered) = (0, 0);
    for _ in 0..TWO_MONTHS {
        model.step().unwrap();
        assert_eq!(total_money(&model), 50);
        let events = model.take_events();
        created += events
            .iter()
            .flat_map(|event| event.changes.iter())
            .map(|change| match change {
                Change::Added {
                    resource, amount, ..
                } if resource == "labour" => *amount,
                _ => 0,
            })
            .sum::<i64>();
        delivered += labour_gained(&events, 0);
    }
    // Worker 2 works 42 days of 8 hours; worker 1 works days 15 to 42.
    assert_eq!(delivered, 42 * 8 + 28 * 8);
    assert_eq!(created, delivered);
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

#[test]
fn two_runs_with_the_same_seed_are_identical() {
    let (manifest, modules) = two_months();
    let mut first = Model::start(manifest.clone(), &modules).unwrap();
    let mut second = Model::start(manifest, &modules).unwrap();
    assert_eq!(
        history(&mut first, 1, TWO_MONTHS),
        history(&mut second, 1, TWO_MONTHS)
    );
}

#[test]
fn a_checkpoint_mid_month_resumed_matches_the_uninterrupted_run() {
    let (manifest, modules) = two_months();
    let mut whole = Model::start(manifest.clone(), &modules).unwrap();
    let expected = history(&mut whole, 1, TWO_MONTHS);
    let mut model = Model::start(manifest, &modules).unwrap();
    history(&mut model, 1, 10);
    let mut resumed = Model::load(&model.save().unwrap(), &modules).unwrap();
    assert_eq!(history(&mut resumed, 11, TWO_MONTHS), expected[10..]);
}

#[test]
fn employment_refuses_to_pay_at_the_start_of_the_period() {
    let mut manifest = employment_manifest(60, 1_000, &[]);
    common::set_parameter(
        &mut manifest,
        "employment",
        "at",
        Value::String("start".to_string()),
    );
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "employment");
            assert!(reason.contains("start"), "{reason}");
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn a_short_firm_scales_each_workers_due_in_proportion_to_what_it_has() {
    // Worker 2 is linked all 21 ticks (due 60); worker 1 from tick 15 (due 20). The bill is 80
    // and the firm has 40, so they get 30 and 10, and the wage becomes 60 * 40 / 80 = 30.
    let (mut manifest, modules) = two_months();
    manifest.initial[0]
        .values
        .retain(|(name, _)| name != "money");
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(40).into()));
    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
    }
    model.take_events();
    model.step().unwrap();
    assert_eq!([1, 2].map(|w| number(&model, w, "money")), [10, 30]);
    assert_eq!(number(&model, 0, "money"), 0);
    assert_eq!(number(&model, 0, "wage"), 30);
    assert_eq!(
        wage_cuts(&mut model),
        [(Value::Integer(60), Value::Integer(30))]
    );
}

fn install_raiser(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("raise", "policy", |tick| {
        if tick.number() == 5 {
            let mut tx = tick.begin("raise", None, &[], &[])?;
            tx.set_property(id(0), "wage", Value::Integer(63))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn with_cut_period_and_no_cut_another_modules_wage_change_is_not_undone() {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let mut manifest = employment_manifest(60, 1_000, &[worker(), worker()]);
    common::set_parameter(
        &mut manifest,
        "employment",
        "cut",
        Value::String("period".to_string()),
    );
    manifest.modules.push(common::uses("raiser"));
    let mut modules = catalogue();
    modules.push(common::module(
        "raiser",
        vec![],
        vec![],
        vec![],
        install_raiser,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 0..22 {
        model.step().unwrap();
    }
    assert_eq!(number(&model, 0, "wage"), 63);
}

#[test]
fn employment_refuses_a_worker_type_without_jobless() {
    let mut manifest = employment_manifest(60, 1_000, &[]);
    common::without_property(&mut manifest, "worker", "jobless");
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "employment");
            assert!(reason.contains("jobless"), "{reason}");
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn with_cut_period_a_firm_type_without_uncut_wage_installs_and_runs() {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let mut manifest = employment_manifest(60, 50, &[worker(), worker()]);
    common::set_parameter(
        &mut manifest,
        "employment",
        "cut",
        Value::String("period".to_string()),
    );
    common::without_property(&mut manifest, "firm", "uncut_wage");
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..22 {
        model.step().unwrap();
    }
    assert_eq!(number(&model, 0, "wage"), 60);
}
