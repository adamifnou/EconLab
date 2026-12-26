//! Running a number of days at once, keeping only a summary of each.

mod common;

use common::{Installed, bare_manifest, module, process, uses};
use econlab_kernel::{EntityType, Resource, ResourceNature, Value};
use econlab_model::{EntityGroup, Manifest, Model, ModuleUse, Parameter, Setup};
use serde_json::json;

// Every day each farm gains 1 grain; on the day `fail_at` (if not 0) the process then fails.
fn install_grower(setup: &mut Setup<'_>) -> Installed {
    let Some(Value::Integer(fail_at)) = setup.parameter("fail_at").cloned() else {
        return Err("fail_at".into());
    };
    setup.add_process(process("grow", "first", "day", 0, move |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("grow", None, &[], &[])?;
        for id in ids {
            tx.add(id, "grain", 1)?;
        }
        tx.commit()?;
        if tick.number() as i64 == fail_at {
            return Err("kaboom".into());
        }
        Ok(())
    }));
    Ok(())
}

fn model(fail_at: i64) -> Model {
    let grower = econlab_model::Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![Parameter {
            name: "fail_at".to_string(),
            value_type: econlab_kernel::ValueType::Integer {
                min: None,
                max: None,
            },
            default: Some(Value::Integer(0)),
            unit: None,
            per_agent: false,
        }],
        ..module("grower", install_grower)
    };
    let manifest = Manifest {
        modules: vec![ModuleUse {
            parameters: vec![("fail_at".to_string(), Value::Integer(fail_at))],
            ..uses("grower")
        }],
        entity_types: vec![EntityType {
            name: "Farm".to_string(),
            version: 1,
            properties: vec![],
        }],
        resources: vec![Resource {
            name: "grain".to_string(),
            unit: "kg".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        }],
        initial: vec![EntityGroup {
            entity_type: "Farm".to_string(),
            count: 2,
            values: vec![],
            stocks: vec![("grain".to_string(), 10)],
        }],
        ..bare_manifest()
    };
    Model::start(manifest, &[grower]).unwrap()
}

fn parsed(summaries: &[String]) -> Vec<serde_json::Value> {
    summaries
        .iter()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}

#[test]
fn a_failing_day_stops_the_run_after_the_summaries_so_far_and_stays_stopped() {
    let mut model = model(4);

    let (summaries, error) = model.step_days(9);

    let summaries = parsed(&summaries);
    // Two farms start with 10 grain each and gain 1 each a day.
    assert_eq!(
        summaries
            .iter()
            .map(|s| s["tick"].clone())
            .collect::<Vec<_>>(),
        [json!(1), json!(2), json!(3)]
    );
    assert_eq!(summaries[2]["stocks"], json!({"grain": 26}));
    assert_eq!(
        error.as_deref(),
        Some("process grower/grow in phase first failed at tick 4: kaboom")
    );

    let (more, again) = model.step_days(3);
    assert!(more.is_empty());
    assert_eq!(again, error);
}

#[test]
fn days_that_all_succeed_leave_no_events_behind() {
    let mut model = model(0);

    let (summaries, error) = model.step_days(5);

    assert_eq!(summaries.len(), 5);
    assert_eq!(error, None);
    assert_eq!(model.tick(), 5);
    assert!(model.take_events().is_empty());
}
