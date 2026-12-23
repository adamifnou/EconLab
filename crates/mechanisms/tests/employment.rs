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
