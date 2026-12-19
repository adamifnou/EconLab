use econlab_experiment::{Experiment, run_in_order};
use econlab_mechanisms::catalogue;
use serde_json::Value;

const EXPERIMENT: &str = r#"{
  "manifest": "../../examples/varied-village.json",
  "days": 3,
  "seeds": [1, 2],
  "baseline": "base",
  "scenarios": [
    {"name": "base", "overrides": []},
    {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
  ],
  "sweeps": [],
  "metrics": [
    {"name": "households", "count": "household"},
    {"name": "unmet", "distribution": {"entity_type": "household", "property": "unmet"}}
  ]
}"#;

const STATISTICS: [&str; 10] = [
    "min", "p10", "p25", "median", "p75", "p90", "max", "mean", "sd", "gini",
];

#[test]
fn natural_order_run_records_one_row_per_scenario_seed_tick_and_metric_in_that_order() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, &manifest, &catalogue).expect("valid");
    let order: Vec<usize> = (0..4).collect();
    let text = run_in_order(&experiment, &catalogue, &order).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("output is JSON");
    let rows = output["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 2 * 2 * 3 * 11);

    let mut metrics = vec!["households".to_string()];
    metrics.extend(STATISTICS.iter().map(|s| format!("unmet.{s}")));
    let mut expected = rows.iter();
    for scenario in ["base", "big batches"] {
        for seed in [1, 2] {
            for tick in 1..=3 {
                for metric in &metrics {
                    let row = expected.next().expect("row");
                    assert_eq!(row["scenario"], scenario);
                    assert_eq!(row["seed"], seed);
                    assert_eq!(row["tick"], tick);
                    assert_eq!(row["metric"], metric.as_str());
                    if metric == "households" {
                        assert!(row["value"].is_i64(), "count is whole: {row}");
                    }
                }
            }
        }
    }
}
