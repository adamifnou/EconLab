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
            default: Value::Integer(8).into(),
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
        description: Default::default(),
        repeatable: false,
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

fn integer_property(name: &str, min: Option<i64>, max: Option<i64>) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min, max },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// A "thing" with properties x, y (0 to 10) and z, and a rule of the "planning" phase.
fn thing_rule(id: &str, when: (&str, &str, i64), then: (&str, &str, i64)) -> Rule {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "name": id,
        "description": "",
        "active": true,
        "phase": "planning",
        "priority": 0,
        "policy": "priority",
        "entity_type": "thing",
        "when": {"property": when.0, "compare": when.1, "value": when.2},
        "then": {"property": then.0, "action": then.1, "value": then.2}
    }))
    .unwrap()
}

fn thing_group(x: i64, y: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "thing".to_string(),
        count: 1,
        values: vec![
            ("x".to_string(), Value::Integer(x).into()),
            ("y".to_string(), Value::Integer(y).into()),
        ],
        stocks: vec![],
    }
}

fn things(groups: Vec<EntityGroup>, rules: Vec<Rule>, catalogue: &[Module]) -> Model {
    let manifest = Manifest {
        modules: catalogue.iter().map(|m| uses(&m.id)).collect(),
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Institutions || catalogue.is_empty())
            .collect(),
        entity_types: vec![EntityType {
            name: "thing".to_string(),
            version: 1,
            properties: vec![
                integer_property("x", None, None),
                integer_property("y", Some(0), Some(10)),
                integer_property("z", None, None),
            ],
        }],
        initial: groups,
        phases: standard_phases(),
        rules,
        ..bare_manifest()
    };
    Model::start(manifest, catalogue).unwrap()
}

fn property_of(model: &Model, entity: usize, name: &str) -> i64 {
    let id = model.world().entity_ids().nth(entity).unwrap();
    match model.world().property(id, name).unwrap() {
        Value::Integer(n) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn rules_of_one_phase_read_the_world_from_before_the_phase_and_do_not_cascade() {
    // A sets x to 10; B, listed after A, sets y to 1 when x is 10.
    let rules = vec![
        thing_rule("a", ("x", ">=", 0), ("x", "set", 10)),
        thing_rule("b", ("x", "=", 10), ("y", "set", 1)),
    ];
    let mut model = things(vec![thing_group(0, 0)], rules, &[]);

    model.step_days(1);
    assert_eq!(property_of(&model, 0, "x"), 10);
    assert_eq!(property_of(&model, 0, "y"), 0);

    model.step_days(1);
    assert_eq!(property_of(&model, 0, "y"), 1);
}

/// The y the "later" process saw in `production`, after the rule's phase `planning`.
static SEEN_AFTER_RULE: AtomicI64 = AtomicI64::new(-1);

// In `planning`, with the rule, sets y to 1; in `production`, notes y.
fn install_same_phase(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(process("set", "planning", "day", 0, |tick| {
        let id = tick.entity_ids().next().unwrap();
        let mut tx = tick.begin("set", None, &[], &[])?;
        tx.set_property(id, "y", Value::Integer(1))?;
        tx.commit()?;
        Ok(())
    }));
    setup.add_process(process("note", "production", "day", 0, |tick| {
        let id = tick.entity_ids().next().unwrap();
        if let Value::Integer(y) = tick.property(id, "y")? {
            SEEN_AFTER_RULE.store(y, Ordering::SeqCst);
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_rule_runs_after_its_phases_module_processes_and_before_later_phases() {
    let catalogue = [Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::Institutions],
        ..module("same_phase", install_same_phase)
    }];
    // The module sets y to 1 in `planning`; the rule raises y to at least 4 there too.
    let rules = vec![thing_rule("raise", ("y", ">=", 0), ("y", "at_least", 4))];
    let mut model = things(vec![thing_group(0, 9)], rules, &catalogue);

    model.step_days(1);

    assert_eq!(property_of(&model, 0, "y"), 4);
    assert_eq!(SEEN_AFTER_RULE.load(Ordering::SeqCst), 4);
}

#[test]
fn a_rule_that_overflows_or_breaks_a_bound_fails_the_step_naming_it_and_commits_none_of_the_phase()
{
    // Entity 0 is fine; entity 1 trips the rule. `bump` would change z of both.
    let bump = || thing_rule("bump", ("y", ">=", 0), ("z", "add", 1));
    let cases = [
        (
            thing_group(i64::MAX, 5),
            thing_rule("sum-too-big", ("y", ">=", 0), ("x", "add", 1)),
        ),
        (
            thing_group(0, 9),
            thing_rule("too-high", ("y", "=", 9), ("y", "add", 5)),
        ),
    ];
    for (second, trip) in cases {
        let id = trip.id.clone();
        let mut model = things(vec![thing_group(0, 5), second], vec![bump(), trip], &[]);

        let (_, error) = model.step_days(1);

        let error = error.unwrap_or_else(|| panic!("{id}: the step did not fail"));
        for wanted in [id.as_str(), "entity 1"] {
            assert!(error.contains(wanted), "{id}: {wanted} not in {error}");
        }
        assert!(error.contains(if id == "sum-too-big" { "x" } else { "y" }));
        for entity in 0..2 {
            assert_eq!(property_of(&model, entity, "z"), 0, "{id}: z of {entity}");
        }
        assert_eq!(property_of(&model, 0, "y"), 5, "{id}");
        assert_eq!(property_of(&model, 0, "x"), 0, "{id}");
    }
}

#[test]
fn start_refuses_rules_that_cannot_work_naming_the_rule_and_the_culprit() {
    let widget = EntityType {
        name: "widget".to_string(),
        version: 1,
        properties: vec![
            integer_property("count", None, None),
            Property {
                optional: true,
                ..integer_property("maybe", None, None)
            },
            Property {
                mutable: false,
                ..integer_property("serial", None, None)
            },
            Property {
                value_type: ValueType::Boolean,
                default: Value::Boolean(false).into(),
                ..integer_property("flag", None, None)
            },
        ],
    };
    // A rule that is fine, with `change` applied to its JSON.
    let rule = |id: &str, change: serde_json::Value| -> Rule {
        let mut json = serde_json::json!({
            "id": id,
            "name": id,
            "description": "",
            "active": true,
            "phase": "planning",
            "priority": 0,
            "policy": "priority",
            "entity_type": "widget",
            "when": {"property": "count", "compare": ">=", "value": 0},
            "then": {"property": "count", "action": "add", "value": 1}
        });
        json.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        serde_json::from_value(json).unwrap()
    };
    let when = |property: &str| serde_json::json!({"when": {"property": property, "compare": ">=", "value": 0}});
    let then = |property: &str| serde_json::json!({"then": {"property": property, "action": "set", "value": 1}});
    let cases: Vec<(Vec<Rule>, &str, &str)> = vec![
        (
            vec![rule("r-type", serde_json::json!({"entity_type": "ghost"}))],
            "r-type",
            "ghost",
        ),
        (
            vec![rule(
                "r-inactive",
                serde_json::json!({"entity_type": "phantom", "active": false}),
            )],
            "r-inactive",
            "phantom",
        ),
        (
            vec![rule("r-when", when("no-such-when"))],
            "r-when",
            "no-such-when",
        ),
        (
            vec![rule("r-then", then("no-such-then"))],
            "r-then",
            "no-such-then",
        ),
        (
            vec![rule(
                "r-phase",
                serde_json::json!({"phase": "no-such-phase"}),
            )],
            "r-phase",
            "no-such-phase",
        ),
        (vec![rule("r-fixed", then("serial"))], "r-fixed", "serial"),
        (
            vec![rule("r-flag-when", when("flag"))],
            "r-flag-when",
            "flag",
        ),
        (
            vec![rule("r-flag-then", then("flag"))],
            "r-flag-then",
            "flag",
        ),
        (
            vec![rule("r-maybe-when", when("maybe"))],
            "r-maybe-when",
            "maybe",
        ),
        (
            vec![rule("r-maybe-then", then("maybe"))],
            "r-maybe-then",
            "maybe",
        ),
        (
            vec![
                rule("twin", serde_json::json!({})),
                rule("twin", serde_json::json!({})),
            ],
            "twin",
            "twice",
        ),
        (
            vec![rule("r-policy", serde_json::json!({"policy": "max"}))],
            "r-policy",
            "max",
        ),
    ];
    for (rules, id, culprit) in cases {
        let manifest = Manifest {
            absent: ALL_CATEGORIES.to_vec(),
            entity_types: vec![widget.clone()],
            phases: standard_phases(),
            rules,
            ..bare_manifest()
        };

        let error = Model::start(manifest, &[])
            .err()
            .unwrap_or_else(|| panic!("{id}: start accepted the manifest"))
            .to_string();

        assert!(error.contains(id), "{id}: not in {error}");
        assert!(error.contains(culprit), "{culprit}: not in {error}");
        if culprit == "maybe" {
            assert!(error.contains("optional"), "{id}: no 'optional' in {error}");
        }
    }
}

// Guards household savings, as a money module would.
fn install_guard(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.guard("household", "savings");
    Ok(())
}

#[test]
fn a_rule_may_read_a_guarded_property_but_not_change_it() {
    let catalogue = [Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::Institutions],
        ..module("guard", install_guard)
    }];
    let start = |rule: serde_json::Value| {
        let manifest = Manifest {
            modules: vec![uses("guard")],
            absent: ALL_CATEGORIES
                .into_iter()
                .filter(|category| *category != Category::Institutions)
                .collect(),
            entity_types: vec![EntityType {
                name: "household".to_string(),
                version: 1,
                properties: vec![
                    integer_property("hours", None, None),
                    integer_property("savings", None, None),
                ],
            }],
            phases: standard_phases(),
            rules: vec![serde_json::from_value(rule).unwrap()],
            ..bare_manifest()
        };
        Model::start(manifest, &catalogue)
            .err()
            .map(|e| e.to_string())
    };
    let rule = |id: &str, when: &str, then: &str| {
        serde_json::json!({
            "id": id,
            "name": id,
            "description": "",
            "active": true,
            "phase": "planning",
            "priority": 0,
            "policy": "priority",
            "entity_type": "household",
            "when": {"property": when, "compare": ">", "value": 0},
            "then": {"property": then, "action": "set", "value": 1}
        })
    };

    assert_eq!(start(rule("reads-savings", "savings", "hours")), None);

    let error = start(rule("sets-savings", "hours", "savings")).expect("start accepted it");
    assert!(error.contains("sets-savings"), "{error}");
    assert!(error.contains("savings"), "{error}");
    assert!(error.contains("guards"), "{error}");
}

#[test]
fn saving_mid_run_and_loading_gives_the_same_run_as_an_uninterrupted_one() {
    // x grows by 2 every day, and y is topped up to 3 whenever x passes 5.
    let rules = || {
        vec![
            thing_rule("grow", ("x", ">=", 0), ("x", "add", 2)),
            thing_rule("top-up", ("x", ">", 5), ("y", "at_least", 3)),
        ]
    };
    let mut straight = things(vec![thing_group(0, 0)], rules(), &[]);
    let (all, error) = straight.step_days(6);
    assert_eq!(error, None);

    let mut first = things(vec![thing_group(0, 0)], rules(), &[]);
    first.step_days(3);
    let saved = first.save().unwrap();
    let mut resumed = Model::load(&saved, &[]).unwrap();
    let (rest, error) = resumed.step_days(3);

    assert_eq!(error, None);
    assert_eq!(rest, all[3..]);
    assert_eq!(property_of(&resumed, 0, "x"), 12);
    assert_eq!(property_of(&resumed, 0, "y"), 3);
    assert_eq!(resumed.save().unwrap(), straight.save().unwrap());
}

#[test]
fn a_rule_of_a_later_phase_sees_what_a_rule_of_an_earlier_phase_committed_the_same_tick() {
    let later = |id: &str, phase: &str, when: (&str, &str, i64), then: (&str, &str, i64)| Rule {
        phase: phase.to_string(),
        ..thing_rule(id, when, then)
    };
    let rules = vec![
        // `planning` comes before `production`.
        later("early", "planning", ("x", ">=", 0), ("x", "set", 10)),
        later("late", "production", ("x", "=", 10), ("y", "set", 1)),
    ];
    let mut model = things(vec![thing_group(0, 0)], rules, &[]);

    model.step_days(1);

    assert_eq!(property_of(&model, 0, "x"), 10);
    assert_eq!(property_of(&model, 0, "y"), 1);
}
