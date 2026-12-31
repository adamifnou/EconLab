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

fn manifest_text(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../examples/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("example manifest")
}

fn output_for(manifest: &str, order: &[usize]) -> Result<String, econlab_experiment::RunError> {
    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, manifest, &catalogue).expect("valid");
    run_in_order(&experiment, &catalogue, order)
}

#[test]
fn output_is_byte_identical_for_any_order_of_runs_and_bad_orders_are_refused() {
    let manifest = manifest_text("varied-village");
    let natural = output_for(&manifest, &[0, 1, 2, 3]).expect("natural");
    assert_eq!(
        natural,
        output_for(&manifest, &[3, 2, 1, 0]).expect("reversed")
    );
    assert_eq!(
        natural,
        output_for(&manifest, &[2, 0, 3, 1]).expect("interleaved")
    );
    assert!(
        output_for(&manifest, &[0, 1, 1, 3]).is_err(),
        "repeated index"
    );
    assert!(output_for(&manifest, &[0, 1, 2]).is_err(), "missing index");
}

#[test]
fn metadata_records_engine_modules_manifest_hash_prng_environment_and_seeds() {
    let varied = manifest_text("varied-village");
    let output: Value =
        serde_json::from_str(&output_for(&varied, &[0, 1, 2, 3]).expect("runs")).expect("JSON");
    let meta = &output["metadata"];
    assert_eq!(meta["engine"], econlab_kernel::engine_version());
    assert_eq!(
        meta["modules"],
        serde_json::json!([
            {"id": "random_need", "version": 1},
            {"id": "mean_price", "version": 1},
            {"id": "planned_spending", "version": 1},
            {"id": "issued_money", "version": 1},
            {"id": "recipe", "version": 1},
            {"id": "adjusting_prices", "version": 1},
            {"id": "business", "version": 1},
            {"id": "population", "version": 1}
        ])
    );
    assert_eq!(meta["prng"], "SipHash-2-4");
    assert_eq!(meta["seeds"], serde_json::json!([1, 2]));
    assert!(
        !meta["environment"]
            .as_str()
            .expect("environment text")
            .is_empty(),
        "environment"
    );

    let hash = |text: &str| {
        let value: Value =
            serde_json::from_str(&output_for(text, &[0, 1, 2, 3]).expect("runs")).expect("JSON");
        value["metadata"]["manifest_hash"]
            .as_str()
            .expect("hash text")
            .to_string()
    };
    let varied_hash = hash(&varied);
    assert!(!varied_hash.is_empty());
    assert_eq!(varied_hash, hash(&varied));
    assert_ne!(varied_hash, hash(&manifest_text("first-village")));
}

#[test]
fn metadata_records_days_scenarios_with_their_own_hashes_and_the_metric_definitions() {
    let manifest = manifest_text("varied-village");
    let metadata_of = |experiment: &str| -> Value {
        let catalogue = catalogue();
        let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
        let text = run_in_order(&experiment, &catalogue, &[0, 1, 2, 3]).expect("runs");
        let mut output: Value = serde_json::from_str(&text).expect("JSON");
        output["metadata"].take()
    };
    let meta = metadata_of(EXPERIMENT);
    assert_eq!(meta["days"], 3);

    let scenarios = meta["scenarios"].as_array().expect("scenarios");
    assert_eq!(scenarios.len(), 2);
    assert_eq!(scenarios[0]["name"], "base");
    assert_eq!(scenarios[0]["overrides"], serde_json::json!([]));
    let base_hash = scenarios[0]["manifest_hash"].as_str().expect("hash text");
    assert!(!base_hash.is_empty());
    assert_eq!(
        metadata_of(EXPERIMENT)["scenarios"][0]["manifest_hash"],
        scenarios[0]["manifest_hash"],
        "same experiment, same scenario hash"
    );
    assert_eq!(scenarios[1]["name"], "big batches");
    assert_eq!(
        scenarios[1]["overrides"],
        serde_json::json!([{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}])
    );
    let big = scenarios[1]["manifest_hash"].as_str().expect("hash text");
    assert!(!big.is_empty());
    assert_ne!(scenarios[1]["manifest_hash"], scenarios[0]["manifest_hash"]);

    assert_eq!(
        meta["metrics"],
        serde_json::json!([
            {"name": "households", "count": "household"},
            {"name": "unmet", "distribution": {"entity_type": "household", "property": "unmet"}}
        ])
    );

    let other = metadata_of(&EXPERIMENT.replace(r#"{"Integer": 6}"#, r#"{"Integer": 2}"#));
    assert_ne!(
        other["scenarios"][1]["manifest_hash"], scenarios[1]["manifest_hash"],
        "a different override value is a different scenario"
    );
    assert_ne!(other["scenarios"], meta["scenarios"]);
}

#[test]
fn every_three_records_only_ticks_three_and_six_and_the_metadata_records_every() {
    let manifest = manifest_text("varied-village");
    let catalogue = catalogue();
    let run = |experiment: &str| -> Value {
        let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
        let text = run_in_order(&experiment, &catalogue, &[0, 1, 2, 3]).expect("runs");
        serde_json::from_str(&text).expect("JSON")
    };
    let sampled = run(&EXPERIMENT.replace(r#""days": 3,"#, r#""days": 6, "every": 3,"#));
    let rows = sampled["rows"].as_array().expect("rows");
    // 2 scenarios x 2 seeds x 2 sampled ticks x 11 metric rows.
    assert_eq!(rows.len(), 2 * 2 * 2 * 11);
    let mut expected = rows.iter();
    for scenario in ["base", "big batches"] {
        for seed in [1, 2] {
            for tick in [3, 6] {
                for _ in 0..11 {
                    let row = expected.next().expect("row");
                    assert_eq!(row["scenario"], scenario);
                    assert_eq!(row["seed"], seed);
                    assert_eq!(row["tick"], tick);
                }
            }
        }
    }
    assert_eq!(sampled["metadata"]["every"], 3);
    assert_eq!(sampled["metadata"]["days"], 6);
    assert_eq!(run(EXPERIMENT)["metadata"]["every"], 1);
}

// Hand table for tests/where-village.json (subsistence only; households eat min(need, bread) daily).
// Group A: 2 households, need 2, bread 7 -> eat 2,2,2,1,0,0: unmet after day 3 = 0, day 6 = 2.
// Group B: 3 households, need 3, no bread -> unmet 3 on every day.
//   metric (where on unmet)            tick 3   tick 6
//   count, at_least 1                     3        5
//   count, at_most 2                      2        2
//   count, at_least 1 and at_most 2       0        2
//   distribution min/max/mean, at_most 2  0/0/0    2/2/2   (only group A qualifies)
#[test]
fn where_keeps_only_entities_whose_property_is_in_range_at_the_rows_tick() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/where-village.json"
    ))
    .expect("where-village manifest");
    let experiment = r#"{
      "manifest": "tests/where-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{"name": "base", "overrides": []}],
      "sweeps": [],
      "metrics": [
        {"name": "hurting", "count": "household", "where": {"property": "unmet", "at_least": 1}},
        {"name": "low", "count": "household", "where": {"property": "unmet", "at_most": 2}},
        {"name": "between", "count": "household", "where": {"property": "unmet", "at_least": 1, "at_most": 2}},
        {"name": "unmet_low", "distribution": {"entity_type": "household", "property": "unmet"}, "where": {"property": "unmet", "at_most": 2}}
      ]
    }"#;
    let catalogue = catalogue();
    let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> f64 {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .as_f64()
            .expect("number")
    };
    for (metric, at3, at6) in [
        ("hurting", 3.0, 5.0),
        ("low", 2.0, 2.0),
        ("between", 0.0, 2.0),
        ("unmet_low.min", 0.0, 2.0),
        ("unmet_low.max", 0.0, 2.0),
        ("unmet_low.mean", 0.0, 2.0),
    ] {
        assert_eq!(value(metric, 3), at3, "{metric} at 3");
        assert_eq!(value(metric, 6), at6, "{metric} at 6");
    }
}

// Hand table for tests/where-village.json: group A (2 households) starts with 7 bread each and
// each eats 2 a day, so bread held is 2 x (7 - 6) = 2 after day 3 and 0 after day 6; group B holds none.
//   stock bread of households:  tick 3 = 2, tick 6 = 0 (one whole-number row each)
#[test]
fn stock_metric_totals_the_resource_held_by_the_entity_type_at_the_rows_tick() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/where-village.json"
    ))
    .expect("where-village manifest");
    let experiment = r#"{
      "manifest": "tests/where-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{"name": "base", "overrides": []}],
      "sweeps": [],
      "metrics": [{"name": "bread", "stock": {"entity_type": "household", "resource": "bread"}}]
    }"#;
    let catalogue = catalogue();
    let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let rows = output["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2);
    for (row, (tick, bread)) in rows.iter().zip([(3, 2), (6, 0)]) {
        assert_eq!(row["metric"], "bread");
        assert_eq!(row["tick"], tick);
        assert_eq!(row["value"], bread);
        assert!(row["value"].is_i64(), "whole number: {row}");
    }
}

// Hand table for tests/where-village.json, property unmet (group A: 2 households, group B: 3 with 3).
//   day:                          1   2   3   4   5   6
//   unmet of each A household:    0   0   0   1   2   2
//   unmet of each B household:    3   3   3   3   3   3
//   daily total, all households:  9   9   9  11  13  13
//   daily total, unmet >= 2:      9   9   9   9  13  13   (A joins on day 5)
//   metric                       tick 3   tick 6
//   end                             9       13
//   sum                            27       37    (9+9+9; 11+13+13)
//   sum, where unmet >= 2          27       35    (9+9+9; 9+13+13)
#[test]
fn total_metric_gives_the_end_of_window_sum_or_the_daily_sum_over_the_window() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/where-village.json"
    ))
    .expect("where-village manifest");
    let experiment = r#"{
      "manifest": "tests/where-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{"name": "base", "overrides": []}],
      "sweeps": [],
      "metrics": [
        {"name": "end", "total": {"entity_type": "household", "property": "unmet", "over": "end"}},
        {"name": "sum", "total": {"entity_type": "household", "property": "unmet", "over": "sum"}},
        {"name": "sum_urgent", "total": {"entity_type": "household", "property": "unmet", "over": "sum"}, "where": {"property": "unmet", "at_least": 2}}
      ]
    }"#;
    let catalogue = catalogue();
    let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (metric, at3, at6) in [("end", 9, 13), ("sum", 27, 37), ("sum_urgent", 27, 35)] {
        assert_eq!(value(metric, 3), at3, "{metric} at 3");
        assert_eq!(value(metric, 6), at6, "{metric} at 6");
        assert!(value(metric, 6).is_i64(), "{metric} is whole");
    }
}

// Hand table for tests/flow-village.json (subsistence only). Group A: 2 households, need 2, hours 4,
// bread 7; group B: 3 households, need 3, hours 1, no bread; plus 1 bakery that holds nothing.
// Each day "work" adds labour 2x4 + 3x1 = 11, "consume" removes the bread eaten (A eats 2,2,2,1,0,0
// each, so 4,4,4,2,0,0 in all), and the tick's close ("expire") expires the 11 labour again.
//   flow                                            ticks 1-3 (row 3)   ticks 4-6 (row 6)
//   added labour                                           33                  33
//   added labour, entity_type household                    33                  33
//   added labour, entity_type bakery                        0                   0
//   added labour, event work                               33                  33
//   added labour, event expire                              0                   0
//   removed bread, event consume                           12                   2
//   removed bread, entity_type household                   12                   2
//   removed bread, entity_type bakery                       0                   0
//   expired labour                                         33                  33
//   expired labour, event expire                           33                  33
//   expired labour, event work                              0                   0
#[test]
fn flow_added_removed_and_expired_sum_the_window_filtered_by_resource_holder_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/flow-village.json"
    ))
    .expect("flow-village manifest");
    let cases = [
        (
            "added",
            "labour",
            r#""change": "added", "resource": "labour""#,
            33,
            33,
        ),
        (
            "added_hh",
            "labour",
            r#""change": "added", "resource": "labour", "entity_type": "household""#,
            33,
            33,
        ),
        (
            "added_bakery",
            "labour",
            r#""change": "added", "resource": "labour", "entity_type": "bakery""#,
            0,
            0,
        ),
        (
            "added_work",
            "labour",
            r#""change": "added", "resource": "labour", "event": "work""#,
            33,
            33,
        ),
        (
            "added_expire",
            "labour",
            r#""change": "added", "resource": "labour", "event": "expire""#,
            0,
            0,
        ),
        (
            "removed_consume",
            "bread",
            r#""change": "removed", "resource": "bread", "event": "consume""#,
            12,
            2,
        ),
        (
            "removed_hh",
            "bread",
            r#""change": "removed", "resource": "bread", "entity_type": "household""#,
            12,
            2,
        ),
        (
            "removed_bakery",
            "bread",
            r#""change": "removed", "resource": "bread", "entity_type": "bakery""#,
            0,
            0,
        ),
        (
            "expired",
            "labour",
            r#""change": "expired", "resource": "labour""#,
            33,
            33,
        ),
        (
            "expired_expire",
            "labour",
            r#""change": "expired", "resource": "labour", "event": "expire""#,
            33,
            33,
        ),
        (
            "expired_work",
            "labour",
            r#""change": "expired", "resource": "labour", "event": "work""#,
            0,
            0,
        ),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, _, flow, _, _)| format!(r#"{{"name": "{name}", "flow": {{{flow}}}}}"#))
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/flow-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, _, at3, at6) in cases {
        assert_eq!(value(name, 3), at3, "{name} at 3");
        assert_eq!(value(name, 6), at6, "{name} at 6");
    }
}

// Hand table for tests/trade-village.json (first-village shrunk to 2 households, 1 bakery).
// Each household has need 3, hours 8; the bakery turns 8 labour into 4 bread per batch. Each day:
// "work" adds 16 labour; "assign" transfers the 16 labour households -> bakery; "produce" makes
// 2 batches (16 labour -> 8 bread); "allocate" transfers the 6 bread wanted bakery -> households
// (2 left over stay with the bakery, so there is no shortage); the households eat it.
//   flow (transferred)                              ticks 1-3 (row 3)   ticks 4-6 (row 6)
//   labour, entity_type bakery (receiver)                  48                  48
//   labour, entity_type household (sender, not receiver)    0                   0
//   labour, no entity_type                                 48                  48
//   labour, event assign                                   48                  48
//   labour, event allocate                                  0                   0
//   bread, entity_type household (receiver)               18                  18
//   bread, entity_type bakery (sender, not receiver)        0                   0
//   bread, event allocate                                  18                  18
//   bread, event assign                                     0                   0
#[test]
fn flow_transferred_sums_the_window_filtered_by_the_receivers_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let cases = [
        (
            "labour_to_bakery",
            r#""resource": "labour", "entity_type": "bakery""#,
            48,
            48,
        ),
        (
            "labour_to_household",
            r#""resource": "labour", "entity_type": "household""#,
            0,
            0,
        ),
        ("labour_any", r#""resource": "labour""#, 48, 48),
        (
            "labour_assign",
            r#""resource": "labour", "event": "assign""#,
            48,
            48,
        ),
        (
            "labour_allocate",
            r#""resource": "labour", "event": "allocate""#,
            0,
            0,
        ),
        (
            "bread_to_household",
            r#""resource": "bread", "entity_type": "household""#,
            18,
            18,
        ),
        (
            "bread_to_bakery",
            r#""resource": "bread", "entity_type": "bakery""#,
            0,
            0,
        ),
        (
            "bread_allocate",
            r#""resource": "bread", "event": "allocate""#,
            18,
            18,
        ),
        (
            "bread_assign",
            r#""resource": "bread", "event": "assign""#,
            0,
            0,
        ),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, flow, _, _)| {
            format!(r#"{{"name": "{name}", "flow": {{"change": "transferred", {flow}}}}}"#)
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, at3, at6) in cases {
        assert_eq!(value(name, 3), at3, "{name} at 3");
        assert_eq!(value(name, 6), at6, "{name} at 6");
    }
}

// Hand table for tests/trade-village.json (see the transferred test): `sent` counts the same
// Transferred changes, filtered by the sender's (from) type instead of the receiver's.
//   flow (sent)                                      ticks 1-3 (row 3)   ticks 4-6 (row 6)
//   bread, entity_type bakery (sender)                     18                  18
//   bread, entity_type household (receiver, not sender)     0                   0
//   labour, entity_type household (sender)                 48                  48
//   labour, entity_type bakery (receiver, not sender)       0                   0
//   labour, no entity_type                                 48                  48
//   labour, event assign                                   48                  48
//   labour, event allocate                                  0                   0
#[test]
fn flow_sent_sums_the_window_filtered_by_the_senders_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let cases = [
        (
            "bread_from_bakery",
            r#""resource": "bread", "entity_type": "bakery""#,
            18,
            18,
        ),
        (
            "bread_from_household",
            r#""resource": "bread", "entity_type": "household""#,
            0,
            0,
        ),
        (
            "labour_from_household",
            r#""resource": "labour", "entity_type": "household""#,
            48,
            48,
        ),
        (
            "labour_from_bakery",
            r#""resource": "labour", "entity_type": "bakery""#,
            0,
            0,
        ),
        ("labour_any", r#""resource": "labour""#, 48, 48),
        (
            "labour_assign",
            r#""resource": "labour", "event": "assign""#,
            48,
            48,
        ),
        (
            "labour_allocate",
            r#""resource": "labour", "event": "allocate""#,
            0,
            0,
        ),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, flow, _, _)| {
            format!(r#"{{"name": "{name}", "flow": {{"change": "sent", {flow}}}}}"#)
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, at3, at6) in cases {
        assert_eq!(value(name, 3), at3, "{name} at 3");
        assert_eq!(value(name, 6), at6, "{name} at 6");
    }
}

// Hand table for tests/trade-village.json (see the transferred test): each day the bakery's
// "produce" transforms 16 labour (input) into 8 bread (output), so per 3-tick window bread made is 24.
//   flow (made)                          ticks 1-3 (row 3)   ticks 4-6 (row 6)
//   bread                                       24                  24
//   bread, entity_type bakery                   24                  24
//   bread, entity_type household                 0                   0
//   bread, event produce                        24                  24
//   bread, event allocate                        0                   0
//   labour (only ever an input)                  0                   0
#[test]
fn flow_made_sums_transform_outputs_only_filtered_by_transformer_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let cases = [
        ("bread", r#""resource": "bread""#, 24),
        (
            "bread_bakery",
            r#""resource": "bread", "entity_type": "bakery""#,
            24,
        ),
        (
            "bread_household",
            r#""resource": "bread", "entity_type": "household""#,
            0,
        ),
        (
            "bread_produce",
            r#""resource": "bread", "event": "produce""#,
            24,
        ),
        (
            "bread_allocate",
            r#""resource": "bread", "event": "allocate""#,
            0,
        ),
        ("labour", r#""resource": "labour""#, 0),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, flow, _)| {
            format!(r#"{{"name": "{name}", "flow": {{"change": "made", {flow}}}}}"#)
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, expected) in cases {
        assert_eq!(value(name, 3), expected, "{name} at 3");
        assert_eq!(value(name, 6), expected, "{name} at 6");
    }
}

// Hand table for tests/trade-village.json (see the transferred test): `used` counts the inputs
// of transforms. Each day the bakery's "produce" uses 16 labour, so per 3-tick window 48.
//   flow (used)                          ticks 1-3 (row 3)   ticks 4-6 (row 6)
//   labour, entity_type bakery                  48                  48
//   labour, entity_type household                0                   0
//   labour, event produce                       48                  48
//   labour, event allocate                       0                   0
//   bread (only ever an output)                  0                   0
#[test]
fn flow_used_sums_transform_inputs_only_filtered_by_transformer_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let cases = [
        (
            "labour_bakery",
            r#""resource": "labour", "entity_type": "bakery""#,
            48,
        ),
        (
            "labour_household",
            r#""resource": "labour", "entity_type": "household""#,
            0,
        ),
        (
            "labour_produce",
            r#""resource": "labour", "event": "produce""#,
            48,
        ),
        (
            "labour_allocate",
            r#""resource": "labour", "event": "allocate""#,
            0,
        ),
        ("bread", r#""resource": "bread""#, 0),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, flow, _)| {
            format!(r#"{{"name": "{name}", "flow": {{"change": "used", {flow}}}}}"#)
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, expected) in cases {
        assert_eq!(value(name, 3), expected, "{name} at 3");
        assert_eq!(value(name, 6), expected, "{name} at 6");
    }
}

// Reconciliation on tests/trade-village.json (see the transferred test): per type and resource,
// close = open + added + transferred + made - removed - expired - sent - used, each window.
// Opening stock is 0 before tick 1, then the previous row's stock.
//   (type, resource, window)      open added transferred made removed expired sent used close
//   bakery, bread, ticks 1-3        0     0       0       24     0       0     18    0    6
//   bakery, bread, ticks 4-6        6     0       0       24     0       0     18    0   12
//   household, bread, each          0     0      18        0    18       0      0    0    0
//   household, labour, each         0    48       0        0     0       0     48    0    0
//   bakery, labour, each            0     0      48        0     0       0      0   48    0
#[test]
fn flows_reconcile_with_the_closing_stock_in_every_window() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    const KINDS: [&str; 7] = [
        "added",
        "transferred",
        "made",
        "removed",
        "expired",
        "sent",
        "used",
    ];
    // (entity_type, resource, flows per window in KINDS order, closing stock at rows 3 and 6)
    let table: [(&str, &str, [i64; 7], [i64; 2]); 4] = [
        ("bakery", "bread", [0, 0, 24, 0, 0, 18, 0], [6, 12]),
        ("household", "bread", [0, 18, 0, 18, 0, 0, 0], [0, 0]),
        ("household", "labour", [48, 0, 0, 0, 0, 48, 0], [0, 0]),
        ("bakery", "labour", [0, 48, 0, 0, 0, 0, 48], [0, 0]),
    ];
    let mut metrics = Vec::new();
    for (entity_type, resource, _, _) in table {
        let on = format!(r#""entity_type": "{entity_type}", "resource": "{resource}""#);
        metrics.push(format!(
            r#"{{"name": "{entity_type}_{resource}_stock", "stock": {{{on}}}}}"#
        ));
        for kind in KINDS {
            metrics.push(format!(
                r#"{{"name": "{entity_type}_{resource}_{kind}", "flow": {{"change": "{kind}", {on}}}}}"#
            ));
        }
    }
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> i64 {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .as_i64()
            .unwrap_or_else(|| panic!("{metric} at {tick} is not an integer"))
    };
    for (entity_type, resource, flows, closes) in table {
        let name = |kind: &str| format!("{entity_type}_{resource}_{kind}");
        let mut open = 0;
        for (tick, close) in [3, 6].into_iter().zip(closes) {
            let label = format!("{entity_type} {resource} at {tick}");
            for (kind, expected) in KINDS.iter().zip(flows) {
                assert_eq!(value(&name(kind), tick), expected, "{label}: {kind}");
            }
            let stock = value(&name("stock"), tick);
            assert_eq!(stock, close, "{label}: closing stock");
            let [added, transferred, made, removed, expired, sent, used] =
                KINDS.map(|kind| value(&name(kind), tick));
            assert_eq!(
                stock,
                open + added + transferred + made - removed - expired - sent - used,
                "{label}: identity"
            );
            open = stock;
        }
    }
}

// Hand table for tests/increase-village.json (subsistence only). Group A: 2 households, need 2,
// bread 7, unmet starts at 5; group B: 3 households, need 3, no bread. A bakery holds an unmet
// property that never changes. Per household, by day:
//   day:                      1   2   3   4   5   6
//   unmet of A ("consume"):   0   0   0   1   2   2   (day 1 falls 5 -> 0: a decrease of 5)
//   unmet of B ("consume"):   3   3   3   3   3   3   (day 1 rises 0 -> 3)
//   wanted of A ("work"):     0   0   0   1   2   2   (starts 0)
//   wanted of B ("work"):     3   3   3   3   3   3
// Window 1: B rises 3 x 3 = 9 (A's fall of 2 x 5 is ignored); window 2: A rises 2 x (1 + 1) = 4.
//   flow (increase)                      row 3   row 6
//   unmet, any event                       9       4
//   unmet, event consume                   9       4
//   unmet, event work                      0       0
//   wanted, event work                     9       4
//   wanted, event consume                  0       0
//   unmet on bakery                        0       0
#[test]
fn flow_increase_sums_rises_of_a_property_ignoring_falls_by_type_and_event() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/increase-village.json"
    ))
    .expect("increase-village manifest");
    let cases = [
        ("unmet", "household", "unmet", None, 9, 4),
        ("unmet_consume", "household", "unmet", Some("consume"), 9, 4),
        ("unmet_work", "household", "unmet", Some("work"), 0, 0),
        ("wanted_work", "household", "wanted", Some("work"), 9, 4),
        (
            "wanted_consume",
            "household",
            "wanted",
            Some("consume"),
            0,
            0,
        ),
        ("unmet_bakery", "bakery", "unmet", None, 0, 0),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, entity_type, property, event, _, _)| {
            let event = event.map_or(String::new(), |e| format!(r#", "event": "{e}""#));
            format!(
                r#"{{"name": "{name}", "flow": {{"change": "increase", "entity_type": "{entity_type}", "property": "{property}"{event}}}}}"#
            )
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/increase-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, _, _, at3, at6) in cases {
        assert_eq!(value(name, 3), at3, "{name} at 3");
        assert_eq!(value(name, 6), at6, "{name} at 6");
    }
}

// Hand table for tests/trade-village.json. Every day exactly five transactions change something,
// one per process: "work", "assign", "produce", "allocate", "consume" (a transaction that changes
// nothing records no event). All labour is moved or used up, so no "expire" event is recorded.
//   flow (events)                row 3   row 6
//   no event filter               15      15     (5 a day x 3 days)
//   event work                     3       3
//   event allocate                 3       3
//   event expire                   0       0
#[test]
fn flow_events_counts_the_transactions_in_the_window_optionally_of_one_kind() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let cases = [
        ("all", "", 15),
        ("work", r#", "event": "work""#, 3),
        ("allocate", r#", "event": "allocate""#, 3),
        ("expire", r#", "event": "expire""#, 0),
    ];
    let metrics: Vec<String> = cases
        .iter()
        .map(|(name, event, _)| {
            format!(r#"{{"name": "{name}", "flow": {{"change": "events"{event}}}}}"#)
        })
        .collect();
    let experiment = format!(
        r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        metrics.join(",")
    );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0]).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("JSON");
    let value = |metric: &str, tick: i64| -> Value {
        output["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|r| r["metric"] == metric && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))["value"]
            .clone()
    };
    for (name, _, expected) in cases {
        assert_eq!(value(name, 3), expected, "{name} at 3");
        assert_eq!(value(name, 6), expected, "{name} at 6");
    }
}

#[test]
fn output_with_windowed_total_and_flow_metrics_is_byte_identical_for_any_order_of_runs() {
    let manifest = manifest_text("varied-village");
    let text = EXPERIMENT
        .replace(r#""days": 3,"#, r#""days": 6, "every": 3,"#)
        .replace(
            r#""metrics": ["#,
            r#""metrics": [
    {"name": "unmet_sum", "total": {"entity_type": "household", "property": "unmet", "over": "sum"}},
    {"name": "bread_made", "flow": {"change": "made", "resource": "bread"}},
    {"name": "bread_sent", "flow": {"change": "sent", "resource": "bread"}},
    {"name": "labour_used", "flow": {"change": "used", "resource": "labour"}},
    {"name": "events", "flow": {"change": "events"}},"#,
        );
    let catalogue = catalogue();
    let experiment = Experiment::from_text(&text, &manifest, &catalogue).expect("valid");
    let natural = run_in_order(&experiment, &catalogue, &[0, 1, 2, 3]).expect("natural");
    // The new flows must carry real values, or the comparison below proves nothing about them.
    let output: Value = serde_json::from_str(&natural).expect("JSON");
    for name in ["bread_sent", "labour_used"] {
        assert!(
            output["rows"]
                .as_array()
                .expect("rows")
                .iter()
                .any(|r| { r["metric"] == name && r["value"].as_i64().is_some_and(|v| v != 0) }),
            "{name} is zero in every row"
        );
    }
    for order in [[3, 2, 1, 0], [2, 0, 3, 1], [1, 3, 0, 2]] {
        assert_eq!(
            natural,
            run_in_order(&experiment, &catalogue, &order).expect("runs"),
            "{order:?}"
        );
    }
}

// A market of one buyer (entity 0, value 10, money 100) and one seller (entity 1, cost 4) with both
// price bounds at 7 trades exactly once per period, at 7.
fn trade_experiment(events: &str) -> String {
    format!(
        r#"{{"manifest": "one-trade.json", "days": 2, "seeds": [5, 6], "baseline": "base",
        "scenarios": [{{"name": "base", "overrides": []}}], "sweeps": [],
        "metrics": [{{"name": "buyers", "count": "buyer"}}]{events}}}"#
    )
}

fn trade_output(experiment: &str) -> Value {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/one-trade.json"))
            .expect("fixture manifest");
    let catalogue = catalogue();
    let experiment = Experiment::from_text(experiment, &manifest, &catalogue).expect("valid");
    let text = run_in_order(&experiment, &catalogue, &[0, 1]).expect("runs");
    serde_json::from_str(&text).expect("output is JSON")
}

#[test]
fn listed_event_kinds_become_records_with_summed_changes_in_run_order() {
    let output = trade_output(&trade_experiment(r#", "events": ["trade"]"#));
    // Changes are ordered by entity id, then by name; the unit moves from seller 1 to buyer 0.
    let changes = serde_json::json!([
        [0, "money", -7],
        [0, "surplus", 3],
        [0, "units", 1],
        [1, "money", 7],
        [1, "surplus", 3],
        [1, "units", -1]
    ]);
    let expected: Vec<Value> = [5, 6]
        .into_iter()
        .flat_map(|seed| (1..=2).map(move |tick| (seed, tick)))
        .map(|(seed, tick)| {
            serde_json::json!({"scenario": "base", "seed": seed, "tick": tick, "kind": "trade",
                "related": [0, 1], "changes": changes})
        })
        .collect();
    assert_eq!(output["events"], Value::Array(expected));
}

#[test]
fn metadata_records_the_listed_event_kinds_and_has_no_events_key_without_them() {
    let with = trade_output(&trade_experiment(r#", "events": ["trade"]"#));
    assert_eq!(with["metadata"]["events"], serde_json::json!(["trade"]));
    let without = trade_output(&trade_experiment(""));
    assert!(without["metadata"].get("events").is_none());
}

// The `business` mechanism of the varied village: `found` makes a new business (the founder pays
// the stake, 750 in the manifest, to it) and `close` ends one. The record's `status` says which.
#[test]
fn a_found_or_close_record_names_the_entity_that_became_active_or_ended() {
    let manifest = manifest_text("varied-village");
    let catalogue = catalogue();
    let text = r#"{"manifest": "x", "days": 300, "seeds": [1, 2, 3], "baseline": "base",
        "scenarios": [{"name": "base", "overrides": []}], "sweeps": [],
        "metrics": [{"name": "h", "count": "household"}], "events": ["found", "close"]}"#;
    let experiment = Experiment::from_text(text, &manifest, &catalogue).expect("valid");
    let output: Value =
        serde_json::from_str(&run_in_order(&experiment, &catalogue, &[0, 1, 2]).unwrap()).unwrap();
    let records = output["events"].as_array().expect("events");
    let of = |kind: &str| -> Vec<&Value> { records.iter().filter(|r| r["kind"] == kind).collect() };
    let (founded, closed) = (of("found"), of("close"));
    assert!(
        !founded.is_empty() && !closed.is_empty(),
        "{} found, {} close",
        founded.len(),
        closed.len()
    );
    let changes = |record: &Value| record["changes"].as_array().unwrap().clone();

    for record in founded {
        // The new business is the entity that gained the stake in money; the founder paid it.
        let gained = changes(record)
            .into_iter()
            .find(|c| c[1] == "money" && c[2] == 750)
            .unwrap_or_else(|| panic!("no stake gained in {record}"));
        let founder = changes(record)
            .into_iter()
            .find(|c| c[1] == "money" && c[2] == -750)
            .unwrap_or_else(|| panic!("no stake paid in {record}"));
        let status = record["status"]
            .as_array()
            .unwrap_or_else(|| panic!("no status in {record}"));
        assert_eq!(
            status.last().unwrap(),
            &serde_json::json!([gained[0], "active"]),
            "{record}"
        );
        assert!(
            status
                .iter()
                .all(|s| s[0] == gained[0] && s[0] != founder[0]),
            "{record}"
        );
    }
    for record in closed {
        // The owner is related first; the closed business is the one status entry, ended.
        let owner = &record["related"][0];
        let status = record["status"]
            .as_array()
            .unwrap_or_else(|| panic!("no status in {record}"));
        assert_eq!(status.len(), 1, "{record}");
        assert_eq!(status[0][1], "ended", "{record}");
        assert_ne!(&status[0][0], owner, "{record}");
        assert!(
            changes(record).iter().any(|c| c[0] == status[0][0]),
            "{record}"
        );
    }
}
