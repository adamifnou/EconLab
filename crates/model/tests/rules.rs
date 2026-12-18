//! Declarative rules, run by the model in their phase.

use std::sync::atomic::{AtomicI64, Ordering};

use econlab_kernel::{EntityType, Property, Status, Value, ValueType};
use econlab_model::{Category, EntityGroup, Manifest, Model, Module, Rule, standard_phases};

mod common;
use common::{ALL_CATEGORIES, Installed, bare_manifest, module, process, uses};

/// The first household's hours as seen in `information`, the phase before `planning`.
static SEEN_BEFORE_PLANNING: AtomicI64 = AtomicI64::new(-1);

// Ends the third household on the first day, in the first phase, and notes the first
// household's hours just before the rule's phase.
fn install_watcher(setup: &mut econlab_model::Setup<'_>) -> Installed {
    let ids: Vec<_> = setup.world().entity_ids().collect();
    let (first, third) = (ids[0], ids[2]);
    setup.add_process(process("end", "demographics", "day", 0, move |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("end", None, &[], &[])?;
            tx.set_status(third, Status::Ended)?;
            tx.commit()?;
        }
        Ok(())
    }));
    setup.add_process(process("look", "information", "day", 0, move |tick| {
        if let Value::Integer(hours) = tick.property(first, "hours")? {
            SEEN_BEFORE_PLANNING.store(hours, Ordering::SeqCst);
        }
        Ok(())
    }));
    Ok(())
}

fn hours_type(name: &str) -> EntityType {
    EntityType {
        name: name.to_string(),
        version: 1,
        properties: vec![Property {
            name: "hours".to_string(),
            value_type: ValueType::Integer {
                min: None,
                max: None,
            },
            optional: false,
            default: Value::Integer(8),
            unit: None,
            mutable: true,
        }],
    }
}

fn group(entity_type: &str, hours: i64) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count: 1,
        values: vec![("hours".to_string(), Value::Integer(hours).into())],
        stocks: vec![],
    }
}

const MINIMUM_HOURS: &str = r#"{
  "id": "minimum-hours",
  "name": "Minimum hours",
  "description": "Nobody works fewer than 4 hours.",
  "active": true,
  "phase": "planning",
  "priority": 0,
  "policy": "priority",
  "entity_type": "household",
  "when": {"property": "hours", "compare": "<", "value": 4},
  "then": {"property": "hours", "action": "at_least", "value": 4}
}"#;

#[test]
fn a_rule_acts_in_its_phase_on_matching_living_entities_of_its_type_only() {
    let catalogue = vec![Module {
        categories: vec![Category::Institutions],
        ..module("watcher", install_watcher)
    }];
    let manifest = Manifest {
        modules: vec![uses("watcher")],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Institutions)
            .collect(),
        entity_types: vec![hours_type("household"), hours_type("firm")],
        // Households with 2, 6 and 1 hours (the third is ended on day 1), then a firm with 1.
        initial: vec![
            group("household", 2),
            group("household", 6),
            group("household", 1),
            group("firm", 1),
        ],
        phases: standard_phases(),
        rules: vec![serde_json::from_str::<Rule>(MINIMUM_HOURS).unwrap()],
        ..bare_manifest()
    };
    let mut model = Model::start(manifest, &catalogue).unwrap();

    let (_, error) = model.step_days(1);

    assert_eq!(error, None);
    let hours: Vec<Value> = model
        .world()
        .entity_ids()
        .map(|id| model.world().property(id, "hours").unwrap())
        .collect();
    assert_eq!(
        hours,
        [4, 6, 1, 1].map(Value::Integer)
    );
    assert_eq!(SEEN_BEFORE_PLANNING.load(Ordering::SeqCst), 2);
}
