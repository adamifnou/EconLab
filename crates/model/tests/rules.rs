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
    assert_eq!(hours, [4, 6, 1, 1].map(Value::Integer));
    assert_eq!(SEEN_BEFORE_PLANNING.load(Ordering::SeqCst), 2);
}

fn rule(id: &str, priority: i64, when: (&str, i64), then: (&str, i64), active: bool) -> Rule {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "name": id,
        "description": "",
        "active": active,
        "phase": "planning",
        "priority": priority,
        "policy": "priority",
        "entity_type": "household",
        "when": {"property": "hours", "compare": when.0, "value": when.1},
        "then": {"property": "hours", "action": then.0, "value": then.1}
    }))
    .unwrap()
}

/// Households with these hours, one day under these rules; the hours afterwards.
fn after_one_day(hours: &[i64], rules: Vec<Rule>) -> Vec<i64> {
    let manifest = Manifest {
        absent: ALL_CATEGORIES.to_vec(),
        entity_types: vec![hours_type("household")],
        initial: hours.iter().map(|h| group("household", *h)).collect(),
        phases: standard_phases(),
        rules,
        ..bare_manifest()
    };
    let mut model = Model::start(manifest, &[]).unwrap();
    let (_, error) = model.step_days(1);
    assert_eq!(error, None);
    model
        .world()
        .entity_ids()
        .map(|id| match model.world().property(id, "hours").unwrap() {
            Value::Integer(hours) => hours,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn an_inactive_rule_does_nothing() {
    let off = rule("off", 0, ("<", 4), ("set", 99), false);
    assert_eq!(after_one_day(&[2, 6], vec![off]), [2, 6]);
}

#[test]
fn every_comparison_and_every_action_gives_its_result() {
    // Hours 5; the rule sets 99 when `5 <compare> value` holds.
    for (compare, value, holds) in [
        ("<", 5, false),
        ("<", 6, true),
        ("<=", 4, false),
        ("<=", 5, true),
        ("=", 5, true),
        ("=", 6, false),
        (">=", 5, true),
        (">=", 6, false),
        (">", 5, false),
        (">", 4, true),
        ("!=", 5, false),
        ("!=", 6, true),
    ] {
        let r = rule("r", 0, (compare, value), ("set", 99), true);
        let expected = if holds { 99 } else { 5 };
        assert_eq!(
            after_one_day(&[5], vec![r]),
            [expected],
            "5 {compare} {value}"
        );
    }
    // Hours 5, always matched.
    for (action, value, expected) in [
        ("set", 3, 3),
        ("add", 3, 8),
        ("add", -7, -2),
        ("at_least", 3, 5),
        ("at_least", 9, 9),
        ("at_most", 3, 3),
        ("at_most", 9, 5),
    ] {
        let r = rule("r", 0, (">=", 0), (action, value), true);
        assert_eq!(after_one_day(&[5], vec![r]), [expected], "{action} {value}");
    }
}

#[test]
fn the_higher_priority_wins_a_tie_goes_to_the_earlier_rule_and_entity_order_is_irrelevant() {
    // Both rules match any household under 5 hours and set it to different values.
    let low_first = || {
        vec![
            rule("low", 1, ("<", 5), ("set", 100), true),
            rule("high", 5, ("<", 5), ("set", 200), true),
        ]
    };
    let high_first = || {
        vec![
            rule("high", 5, ("<", 5), ("set", 200), true),
            rule("low", 1, ("<", 5), ("set", 100), true),
        ]
    };
    let tied = || {
        vec![
            rule("first", 3, ("<", 5), ("set", 100), true),
            rule("second", 3, ("<", 5), ("set", 200), true),
        ]
    };
    // The matching household is last in one run and first in the other.
    assert_eq!(after_one_day(&[10, 1], low_first()), [10, 200]);
    assert_eq!(after_one_day(&[1, 10], low_first()), [200, 10]);
    assert_eq!(after_one_day(&[10, 1], high_first()), [10, 200]);
    assert_eq!(after_one_day(&[1, 10], high_first()), [200, 10]);
    assert_eq!(after_one_day(&[10, 1], tied()), [10, 100]);
    assert_eq!(after_one_day(&[1, 10], tied()), [100, 10]);
}
