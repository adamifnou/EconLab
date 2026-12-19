use econlab_experiment::{Experiment, Summary, run_in_order};
use econlab_mechanisms::catalogue;
use serde_json::Value;

const EXPERIMENT: &str = r#"{
  "manifest": "../../examples/varied-village.json",
  "days": 3,
  "seeds": [1, 2, 3],
  "baseline": "base",
  "scenarios": [
    {"name": "base", "overrides": []},
    {"name": "same", "overrides": []},
    {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
  ],
  "sweeps": [],
  "metrics": [
    {"name": "households", "count": "household"},
    {"name": "unmet", "distribution": {"entity_type": "household", "property": "unmet"}}
  ]
}"#;

fn output() -> Value {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, &manifest, &catalogue).expect("valid");
    let order: Vec<usize> = (0..9).collect();
    let text = run_in_order(&experiment, &catalogue, &order).expect("runs");
    serde_json::from_str(&text).expect("JSON")
}

#[test]
fn summaries_match_the_rows_pair_against_the_baseline_and_carry_the_causality_note() {
    let output = output();
    let summaries = output["summaries"].as_array().expect("summaries");
    // 3 scenarios x 11 metrics x 3 ticks, in the order of the rows.
    assert_eq!(summaries.len(), 3 * 11 * 3);
    let rows = output["rows"].as_array().expect("rows");

    for s in summaries {
        match s["scenario"].as_str().expect("scenario") {
            "base" => assert!(s["paired"].is_null(), "baseline is not paired with itself"),
            "same" => {
                let p = &s["paired"];
                assert_eq!(p["mean"], 0.0, "{s}");
                assert_eq!(p["sd"], 0.0, "{s}");
                assert_eq!(p["ci95"], serde_json::json!([0.0, 0.0]), "{s}");
            }
            _ => {}
        }
    }

    for metric in ["households", "unmet.mean"] {
        let s = summaries
            .iter()
            .find(|s| s["scenario"] == "big batches" && s["metric"] == metric && s["tick"] == 3)
            .expect("summary");
        let values: Vec<f64> = rows
            .iter()
            .filter(|r| r["scenario"] == "big batches" && r["metric"] == metric && r["tick"] == 3)
            .map(|r| r["value"].as_f64().expect("number"))
            .collect();
        assert_eq!(values.len(), 3);
        assert_eq!(s["n"], 3);
        let expected = Summary::of(&values).expect("summary of seeds");
        let close = |a: &Value, b: f64| (a.as_f64().expect("number") - b).abs() < 1e-9;
        assert!(close(&s["mean"], expected.mean), "{metric} mean {s}");
        assert!(close(&s["sd"], expected.sd), "{metric} sd {s}");
        let (lo, hi) = expected.ci95.expect("three seeds");
        assert!(close(&s["ci95"][0], lo), "{metric} lo {s}");
        assert!(close(&s["ci95"][1], hi), "{metric} hi {s}");
    }

    let note = output["note"].as_str().expect("note");
    for word in [
        "variance",
        "causal",
        "non-null",
        "unadjusted",
        "independent",
        "nearest rank",
    ] {
        assert!(note.contains(word), "note lacks {word:?}: {note}");
    }
}
