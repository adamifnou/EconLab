use econlab_experiment::Experiment;
use econlab_mechanisms::catalogue;

const EXPERIMENT: &str = r#"{
  "manifest": "../../examples/varied-village.json",
  "days": 30,
  "seeds": [1, 2, 3],
  "baseline": "base",
  "scenarios": [
    {"name": "base", "overrides": []},
    {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
  ],
  "sweeps": [{"name": "batch", "module": "recipe", "parameter": "good_per_batch", "values": [{"Integer": 3}, {"Integer": 5}]}],
  "metrics": [
    {"name": "households", "count": "household"},
    {"name": "unmet", "distribution": {"entity_type": "household", "property": "unmet"}}
  ]
}"#;

#[test]
fn valid_experiment_parses_with_listed_scenarios_then_sweep_values_and_its_seeds() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let experiment =
        Experiment::from_text(EXPERIMENT, &manifest, &catalogue()).expect("valid experiment");
    assert_eq!(
        experiment.scenarios(),
        vec!["base", "big batches", "batch=3", "batch=5"]
    );
    assert_eq!(experiment.seeds(), &[1, 2, 3]);
}
