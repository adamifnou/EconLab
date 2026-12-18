//! A tick of a village with `population` and `business` costs what its living entities cost,
//! however many have ended (ticket 17).

use econlab_kernel::{Status, TransactionInfo, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Module, Parameter, Setup};

mod common;
use common::business::{MEASURED, with_business};
use common::population::{person, row, spec};
use common::{adjusting_village, issuing, module};

/// A test module that, as the world is set up, creates `ended` entities of each type that
/// the modules scan, and ends them at once.
fn install_graveyard(setup: &mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>> {
    let Some(Value::Integer(ended)) = setup.parameter("ended").cloned() else {
        return Err("ended must be a whole number".into());
    };
    let info = TransactionInfo {
        kind: "graveyard".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = setup.world().begin(info)?;
    for n in 0..ended {
        let id = tx.create_entity(["person", "household", "bakery"][n as usize % 3], &[])?;
        tx.set_status(id, Status::Ended)?;
    }
    match tx.commit() {
        Ok(_) | Err(econlab_kernel::TransactionError::NothingToCommit) => Ok(()),
        Err(refused) => Err(refused.into()),
    }
}

fn graveyard() -> Module {
    let mut graveyard = module("graveyard", vec![], vec![], vec![], install_graveyard);
    graveyard.parameters = vec![Parameter {
        name: "ended".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    }];
    graveyard
}

/// A village with `households` households of one adult each, `population` and `business`, and
/// `ended` entities that have ended, made outside the run.
fn village(households: usize, ended: i64) -> Manifest {
    let mut village = with_business(
        issuing(adjusting_village(3, 75, 150), "bakery", 10),
        &MEASURED,
    );
    village.entity_types.retain(|t| t.name != "state");
    village.initial.retain(|g| g.entity_type != "state");
    village.initial[0].count = households as u32;
    let mut world = spec();
    world.money = true;
    world.every = "day".to_string();
    world.rows = vec![row(0, 0, 1_000, 2, 0), row(20, 10_000, 5_000, 3, 8)];
    world.people = (0..households).map(|n| person(-9000, Some(n))).collect();
    let mut manifest = world.added_to(village);
    manifest.modules.push(econlab_model::ModuleUse {
        id: "graveyard".to_string(),
        version: 1,
        parameters: vec![("ended".to_string(), Value::Integer(ended))],
    });
    manifest
}

/// The best time over a few repeats of 100 days, with the village built outside the timing.
// Timing is what is measured here, not simulated, so the wall clock is allowed (ADR 0002).
#[allow(clippy::disallowed_types)]
fn best_of_100_days(households: usize, ended: i64) -> std::time::Duration {
    let mut modules = catalogue();
    modules.push(graveyard());
    (0..3)
        .map(|_| {
            let mut model = Model::start(village(households, ended), &modules).unwrap();
            let start = std::time::Instant::now();
            for _ in 0..100 {
                model.step().unwrap();
                model.take_events();
            }
            start.elapsed()
        })
        .min()
        .unwrap()
}

#[test]
fn a_village_day_costs_no_more_with_a_hundred_thousand_ended_entities_than_with_none() {
    let none = best_of_100_days(20, 0);
    let many = best_of_100_days(20, 100_000);
    assert!(
        many < none * 3,
        "100 days took {many:?} with 100,000 ended entities and {none:?} with none (ratio {:.1})",
        many.as_secs_f64() / none.as_secs_f64()
    );
}
