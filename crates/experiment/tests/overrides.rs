//! Ticket 51: scenario overrides of rules and starting groups, through `run_in_order`.

use econlab_experiment::{Experiment, ExperimentError, run_in_order};
use econlab_mechanisms::catalogue;
use serde_json::Value;

/// Runs trade-village for 6 days, sampled every 3, over the given scenarios (a JSON list).
fn run_trade_village(scenarios: &str) -> Value {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let text = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": {scenarios},
      "sweeps": [],
      "metrics": [
        {{"name": "households", "count": "household"}},
        {{"name": "bread", "stock": {{"entity_type": "bakery", "resource": "bread"}}}},
        {{"name": "labour", "flow": {{"change": "added", "resource": "labour", "entity_type": "household"}}}},
        {{"name": "made", "flow": {{"change": "made", "resource": "bread", "entity_type": "bakery"}}}}
      ]
    }}"#
    );
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(&text, &manifest, &catalogue).expect("overrides are accepted");
    let order: Vec<usize> = (0..experiment.scenarios().len()).collect();
    let output = run_in_order(&experiment, &catalogue, &order).expect("runs");
    serde_json::from_str(&output).expect("JSON")
}

fn value(output: &Value, scenario: &str, metric: &str, tick: i64) -> Value {
    output["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["scenario"] == scenario && r["metric"] == metric && r["tick"] == tick)
        .unwrap_or_else(|| panic!("no row {scenario} {metric} {tick}"))["value"]
        .clone()
}

// Hand table for tests/trade-village.json (see run.rs): 2 households and 1 bakery. Each household
// adds 8 labour a day, the bakery turns 8 labour into 4 bread, and the households eat 3 each, so
// the bakery keeps 2 bread a day.
//   scenario                      households   bakery bread, row 3 / row 6   labour added   bread made
//   no overrides                       2               6 / 12                     48            24
//   group 0 (household) count 3        3               9 / 18                     72            36
#[test]
fn a_group_count_override_changes_the_starting_households_and_what_follows() {
    let output = run_trade_village(
        r#"[
        {"name": "base", "overrides": []},
        {"name": "three", "overrides": [{"group": 0, "entity_type": "household", "count": 3}]}
      ]"#,
    );
    // (scenario, households, bread at 3, bread at 6, labour added, bread made)
    for (scenario, households, bread3, bread6, labour, made) in
        [("base", 2, 6, 12, 48, 24), ("three", 3, 9, 18, 72, 36)]
    {
        for tick in [3, 6] {
            let at = |metric| value(&output, scenario, metric, tick);
            assert_eq!(at("households"), households, "{scenario} {tick}");
            assert_eq!(at("labour"), labour, "{scenario} {tick}");
            assert_eq!(at("made"), made, "{scenario} {tick}");
        }
        assert_eq!(
            value(&output, scenario, "bread", 3),
            bread3,
            "{scenario} bread 3"
        );
        assert_eq!(
            value(&output, scenario, "bread", 6),
            bread6,
            "{scenario} bread 6"
        );
    }
}

// Ticket 51 hand table, row "group 0 `hours` {\"Integer\": 4}": households 2, bakery bread 0 / 0,
// labour added 24 and bread made 12 per window.
#[test]
fn a_group_property_override_sets_the_starting_value_of_that_group() {
    let output = run_trade_village(
        r#"[
        {"name": "base", "overrides": []},
        {"name": "short", "overrides": [
          {"group": 0, "entity_type": "household", "property": "hours", "value": {"Integer": 4}}
        ]}
      ]"#,
    );
    for tick in [3, 6] {
        let at = |metric| value(&output, "short", metric, tick);
        assert_eq!(at("households"), 2, "tick {tick}");
        assert_eq!(at("bread"), 0, "tick {tick}");
        assert_eq!(at("labour"), 24, "tick {tick}");
        assert_eq!(at("made"), 12, "tick {tick}");
    }
}

// Ticket 51 hand table, row "group 1 (bakery) bread stock 5": the bakery starts with no bread
// stock, so the override adds one. Households 2, bakery bread 11 / 17, labour added 48, bread
// made 24 per window.
#[test]
fn a_group_stock_override_gives_the_group_a_starting_stock() {
    let output = run_trade_village(
        r#"[
        {"name": "base", "overrides": []},
        {"name": "stocked", "overrides": [
          {"group": 1, "entity_type": "bakery", "resource": "bread", "amount": 5}
        ]}
      ]"#,
    );
    for (tick, bread) in [(3, 11), (6, 17)] {
        let at = |metric| value(&output, "stocked", metric, tick);
        assert_eq!(at("households"), 2, "tick {tick}");
        assert_eq!(at("bread"), bread, "tick {tick}");
        assert_eq!(at("labour"), 48, "tick {tick}");
        assert_eq!(at("made"), 24, "tick {tick}");
    }
}

/// The refusal text of `from_text` for one scenario `probe` with these overrides, on the manifest
/// `model` of the flagship study (rules) or trade-village (groups).
fn refusal_error(flagship: bool, overrides: &str) -> ExperimentError {
    let path = if flagship {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/research/2026-12-19-flagship/model.json"
        )
    } else {
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/trade-village.json")
    };
    let manifest = std::fs::read_to_string(path).expect("manifest");
    let text = format!(
        r#"{{
      "manifest": "model.json", "days": 6, "seeds": [1], "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}, {{"name": "probe", "overrides": [{overrides}]}}],
      "sweeps": [],
      "metrics": [{{"name": "households", "count": "household"}}]
    }}"#
    );
    match Experiment::from_text(&text, &manifest, &catalogue()) {
        Ok(_) => panic!("accepted: {overrides}"),
        Err(e) => e,
    }
}

fn refusal(flagship: bool, overrides: &str) -> String {
    refusal_error(flagship, overrides).to_string()
}

/// The flagship's `alarm` rule as JSON, with `change` applied.
fn alarm_rule(change: impl FnOnce(&mut serde_json::Value)) -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship/model.json"
    );
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("manifest")).expect("JSON");
    let mut rule = manifest["rules"]
        .as_array()
        .and_then(|rules| rules.iter().find(|r| r["id"] == "alarm"))
        .expect("alarm rule")
        .clone();
    change(&mut rule);
    format!(r#"{{"add_rule": {rule}}}"#)
}

fn names(shown: &str, words: &[&str]) {
    for word in words {
        assert!(shown.contains(word), "{shown:?} lacks {word:?}");
    }
}

#[test]
fn an_unknown_rule_id_is_refused() {
    let error = refusal_error(
        true,
        r#"{"rule": "ghost", "field": "active", "value": {"Boolean": false}}"#,
    );
    assert!(
        matches!(error, ExperimentError::BadRuleOverride { .. }),
        "{error:?}"
    );
    names(&error.to_string(), &["probe", "ghost"]);
}

#[test]
fn a_rule_field_other_than_the_four_is_refused() {
    let error = refusal_error(
        true,
        r#"{"rule": "alarm", "field": "colour", "value": {"Integer": 1}}"#,
    );
    assert!(
        matches!(error, ExperimentError::BadRuleOverride { .. }),
        "{error:?}"
    );
    names(&error.to_string(), &["probe", "alarm", "colour"]);
}

#[test]
fn a_rule_value_of_the_wrong_type_is_refused() {
    for (field, value) in [
        ("active", r#"{"Integer": 1}"#),
        ("priority", r#"{"Boolean": true}"#),
    ] {
        let overrides = format!(r#"{{"rule": "alarm", "field": "{field}", "value": {value}}}"#);
        let error = refusal_error(true, &overrides);
        assert!(
            matches!(error, ExperimentError::BadRuleOverride { .. }),
            "{error:?}"
        );
        names(&error.to_string(), &["probe", "alarm", field]);
    }
}

#[test]
fn a_group_index_out_of_range_is_refused() {
    let error = refusal_error(
        false,
        r#"{"group": 7, "entity_type": "household", "count": 3}"#,
    );
    assert!(
        matches!(error, ExperimentError::NoSuchGroup { group: 7, .. }),
        "{error:?}"
    );
    names(&error.to_string(), &["probe", "group 7"]);
}

#[test]
fn an_entity_type_that_is_not_the_groups_type_is_refused() {
    let error = refusal_error(
        false,
        r#"{"group": 0, "entity_type": "bakery", "count": 3}"#,
    );
    assert!(
        matches!(error, ExperimentError::WrongGroupType { group: 0, .. }),
        "{error:?}"
    );
    names(
        &error.to_string(),
        &["probe", "group 0", "bakery", "household"],
    );
}

#[test]
fn a_property_not_declared_on_the_groups_type_is_refused() {
    let shown = refusal(
        false,
        r#"{"group": 0, "entity_type": "household", "property": "nope", "value": {"Integer": 1}}"#,
    );
    names(&shown, &["probe", "nope"]);
}

#[test]
fn a_resource_not_in_the_manifest_is_refused() {
    let shown = refusal(
        false,
        r#"{"group": 1, "entity_type": "bakery", "resource": "gold", "amount": 5}"#,
    );
    names(&shown, &["probe", "gold"]);
}

#[test]
fn an_added_rule_whose_id_already_exists_is_refused() {
    let shown = refusal(true, &alarm_rule(|_| {}));
    names(&shown, &["probe", "alarm"]);
}

#[test]
fn an_added_rule_the_model_refuses_comes_back_as_refused() {
    let rule = alarm_rule(|rule| {
        rule["id"] = "fresh".into();
        rule["when"]["property"] = "no-such-property".into();
    });
    let error = refusal_error(true, &rule);
    assert!(
        matches!(error, ExperimentError::Refused { .. }),
        "{error:?}"
    );
    names(&error.to_string(), &["probe", "fresh"]);
}

#[test]
fn the_metadata_echoes_each_scenario_as_written_with_the_hash_of_its_own_manifest() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship"
    );
    let read = |file: &str| std::fs::read_to_string(format!("{dir}/{file}")).expect(file);
    let rule_of = |file: &str| -> Value {
        let json: Value = serde_json::from_str(&read(file)).expect("JSON");
        json["rules"]
            .as_array()
            .and_then(|rules| rules.iter().find(|r| r["id"] == "minimum-wage"))
            .expect("minimum-wage rule")
            .clone()
    };
    let scenarios = serde_json::json!([
        {"name": "base", "overrides": []},
        {"name": "nohoard", "overrides": [
            {"rule": "alarm", "field": "active", "value": {"Boolean": false}},
            {"rule": "calm", "field": "active", "value": {"Boolean": false}}
        ]},
        {"name": "minwage10", "overrides": [{"add_rule": rule_of("model-minwage-10.json")}]},
        {"name": "minwage40", "overrides": [{"add_rule": rule_of("model-minwage-40.json")}]},
        {"name": "plain", "overrides": [
            {"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 4}}
        ]}
    ]);
    let text = serde_json::json!({
        "manifest": "model.json", "days": 1, "seeds": [1], "baseline": "base",
        "scenarios": scenarios, "sweeps": [],
        "metrics": [{"name": "households", "count": "household"}]
    })
    .to_string();
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&text, &read("model.json"), &catalogue).expect("valid");
    let order: Vec<usize> = (0..5).collect();
    let output = run_in_order(&experiment, &catalogue, &order).expect("runs");
    let output: Value = serde_json::from_str(&output).expect("JSON");
    let echoed = output["metadata"]["scenarios"]
        .as_array()
        .expect("scenarios");
    assert_eq!(echoed.len(), 5);
    for (echo, written) in echoed.iter().zip(scenarios.as_array().expect("list")) {
        assert_eq!(echo["name"], written["name"]);
        assert_eq!(
            echo["overrides"], written["overrides"],
            "{}",
            written["name"]
        );
    }
    // base, nohoard, minwage10, minwage40 each have a manifest of their own; `plain` sets the
    // recipe parameter to its current value, so it hashes as base does.
    let hash = |i: usize| {
        echoed[i]["manifest_hash"]
            .as_str()
            .expect("hash text")
            .to_string()
    };
    let distinct: std::collections::BTreeSet<String> = (0..4).map(hash).collect();
    assert_eq!(
        distinct.len(),
        4,
        "hashes of base, nohoard, minwage10, minwage40"
    );
}

#[test]
fn override_scenarios_give_byte_identical_output_for_any_order_and_on_repeat() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let text = r#"{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1, 2],
      "baseline": "base",
      "scenarios": [
        {"name": "base", "overrides": []},
        {"name": "count", "overrides": [{"group": 0, "entity_type": "household", "count": 3}]},
        {"name": "property", "overrides": [
          {"group": 0, "entity_type": "household", "property": "hours", "value": {"Integer": 4}}
        ]},
        {"name": "stock", "overrides": [
          {"group": 1, "entity_type": "bakery", "resource": "bread", "amount": 5}
        ]}
      ],
      "sweeps": [],
      "metrics": [
        {"name": "households", "count": "household"},
        {"name": "bread", "stock": {"entity_type": "bakery", "resource": "bread"}}
      ]
    }"#;
    let catalogue = catalogue();
    let experiment = Experiment::from_text(text, &manifest, &catalogue).expect("valid");
    let run = |order: &[usize]| run_in_order(&experiment, &catalogue, order).expect("runs");
    let natural = run(&(0..8).collect::<Vec<_>>());
    assert_eq!(natural, run(&(0..8).collect::<Vec<_>>()), "repeat");
    assert_eq!(natural, run(&(0..8).rev().collect::<Vec<_>>()), "reversed");
    assert_eq!(natural, run(&[5, 2, 7, 0, 3, 6, 1, 4]), "shuffled");
}

/// The flagship manifest text, its parsed manifest and an experiment over it with these scenarios.
fn flagship_experiment(scenarios: &Value) -> (econlab_model::Manifest, Experiment) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship/model.json"
    );
    let text = std::fs::read_to_string(path).expect("model.json");
    let base = econlab_model::Manifest::from_text(&text).expect("flagship manifest");
    let experiment = serde_json::json!({
        "manifest": "model.json", "days": 1, "seeds": [1], "baseline": "base",
        "scenarios": scenarios, "sweeps": [],
        "metrics": [{"name": "households", "count": "household"}]
    })
    .to_string();
    let experiment = Experiment::from_text(&experiment, &text, &catalogue()).expect("valid");
    (base, experiment)
}

fn minimum_wage_rule(id: &str) -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship/model-minwage-10.json"
    );
    let json: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("file")).unwrap();
    let mut rule = json["rules"]
        .as_array()
        .and_then(|rules| rules.iter().find(|r| r["id"] == "minimum-wage"))
        .expect("minimum-wage rule")
        .clone();
    rule["id"] = id.into();
    rule
}

#[test]
fn a_stock_override_replaces_a_stock_the_group_already_has() {
    // Flagship group 1 (bakery) starts with capital 75.
    let (base, experiment) = flagship_experiment(&serde_json::json!([
        {"name": "base", "overrides": []},
        {"name": "more", "overrides": [
            {"group": 1, "entity_type": "bakery", "resource": "capital", "amount": 90}
        ]}
    ]));
    assert_eq!(base.initial[1].stocks, vec![("capital".to_string(), 75)]);
    let mut expected = base.clone();
    expected.seed = 1;
    expected.initial[1].stocks = vec![("capital".to_string(), 90)];
    assert_eq!(
        experiment.manifest_for("more", 1).expect("manifest"),
        expected
    );
}

#[test]
fn overrides_apply_in_listed_order_to_a_rule_added_earlier() {
    let (base, experiment) = flagship_experiment(&serde_json::json!([
        {"name": "base", "overrides": []},
        {"name": "off", "overrides": [
            {"add_rule": minimum_wage_rule("floor")},
            {"rule": "floor", "field": "active", "value": {"Boolean": false}},
            {"rule": "floor", "field": "priority", "value": {"Integer": 5}}
        ]}
    ]));
    let mut expected = base.clone();
    expected.seed = 1;
    let mut rule: econlab_model::Rule = serde_json::from_value(minimum_wage_rule("floor")).unwrap();
    rule.active = false;
    rule.priority = 5;
    expected.rules.push(rule);
    assert_eq!(
        experiment.manifest_for("off", 1).expect("manifest"),
        expected
    );
}

#[test]
fn added_rules_keep_their_listed_order_after_the_manifests_rules() {
    let (base, experiment) = flagship_experiment(&serde_json::json!([
        {"name": "base", "overrides": []},
        {"name": "ab", "overrides": [
            {"add_rule": minimum_wage_rule("floor-a")},
            {"add_rule": minimum_wage_rule("floor-b")}
        ]},
        {"name": "ba", "overrides": [
            {"add_rule": minimum_wage_rule("floor-b")},
            {"add_rule": minimum_wage_rule("floor-a")}
        ]}
    ]));
    let tail = |scenario: &str| -> Vec<String> {
        let rules = experiment
            .manifest_for(scenario, 1)
            .expect("manifest")
            .rules;
        assert_eq!(rules.len(), base.rules.len() + 2, "{scenario}");
        assert_eq!(rules[..base.rules.len()], base.rules[..], "{scenario}");
        rules[base.rules.len()..]
            .iter()
            .map(|r| r.id.clone())
            .collect()
    };
    assert_eq!(tail("ab"), ["floor-a", "floor-b"]);
    assert_eq!(tail("ba"), ["floor-b", "floor-a"]);
}
