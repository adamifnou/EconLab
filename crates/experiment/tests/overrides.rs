//! Ticket 51: scenario overrides of rules and starting groups, through `run_in_order`.

use econlab_experiment::{Experiment, run_in_order};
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
