//! Ticket 51: scenario overrides of rules and starting groups, through `run_in_order`.

use econlab_experiment::{Experiment, run_in_order};
use econlab_mechanisms::catalogue;
use serde_json::Value;

// Hand table for tests/trade-village.json (see run.rs): 2 households and 1 bakery. Each household
// adds 8 labour a day, the bakery turns 8 labour into 4 bread, and the households eat 3 each, so
// the bakery keeps 2 bread a day.
//   scenario                      households   bakery bread, row 3 / row 6   labour added   bread made
//   no overrides                       2               6 / 12                     48            24
//   group 0 (household) count 3        3               9 / 18                     72            36
#[test]
fn a_group_count_override_changes_the_starting_households_and_what_follows() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let text = r#"{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [
        {"name": "base", "overrides": []},
        {"name": "three", "overrides": [{"group": 0, "entity_type": "household", "count": 3}]}
      ],
      "sweeps": [],
      "metrics": [
        {"name": "households", "count": "household"},
        {"name": "bread", "stock": {"entity_type": "bakery", "resource": "bread"}},
        {"name": "labour", "flow": {"change": "added", "resource": "labour", "entity_type": "household"}},
        {"name": "made", "flow": {"change": "made", "resource": "bread", "entity_type": "bakery"}}
      ]
    }"#;
    let catalogue = catalogue();
    let experiment = Experiment::from_text(text, &manifest, &catalogue)
        .expect("group count overrides are accepted");
    let output = run_in_order(&experiment, &catalogue, &[0, 1]).expect("runs");
    let output: Value = serde_json::from_str(&output).expect("JSON");
    let value = |scenario: &str, metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["scenario"] == scenario && r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {scenario} {metric} {tick}"))["value"]
            .clone()
    };
    // (scenario, households, bread at 3, bread at 6, labour added, bread made)
    for (scenario, households, bread3, bread6, labour, made) in
        [("base", 2, 6, 12, 48, 24), ("three", 3, 9, 18, 72, 36)]
    {
        for tick in [3, 6] {
            assert_eq!(
                value(scenario, "households", tick),
                households,
                "{scenario} {tick}"
            );
            assert_eq!(value(scenario, "labour", tick), labour, "{scenario} {tick}");
            assert_eq!(value(scenario, "made", tick), made, "{scenario} {tick}");
        }
        assert_eq!(value(scenario, "bread", 3), bread3, "{scenario} bread 3");
        assert_eq!(value(scenario, "bread", 6), bread6, "{scenario} bread 6");
    }
}
