//! Branching runs from a checkpoint.

use econlab_experiment::{Experiment, RunError, branch_seed, run_branches};
use econlab_kernel::{Value as Kv, hash_text};
use econlab_mechanisms::catalogue;
use econlab_model::Model;
use serde_json::{Value, json};

#[test]
fn a_branch_seed_is_the_hash_of_label_slash_index_and_is_the_same_everywhere() {
    assert_eq!(branch_seed("drought", 3), hash_text("drought/3"));
    assert_eq!(branch_seed("drought", 3), 8_564_988_116_961_744_915);
}

const EXPERIMENT: &str = r#"{
  "manifest": "../../examples/varied-village.json",
  "days": 4,
  "every": 2,
  "seeds": [1],
  "baseline": "base",
  "scenarios": [
    {"name": "base", "overrides": []},
    {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
  ],
  "sweeps": [],
  "metrics": [
    {"name": "bread", "stock": {"entity_type": "household", "resource": "bread"}},
    {"name": "money", "total": {"entity_type": "household", "property": "money", "over": "end"}}
  ]
}"#;

/// The bread and money held by the households, as the experiment's metrics define them.
fn held(model: &Model) -> (i64, i64) {
    let world = model.world();
    let (mut bread, mut money) = (0, 0);
    for id in world.living("household") {
        bread += world.stock(id, "bread").unwrap_or(0);
        let Ok(Kv::Integer(n)) = world.property(id, "money") else {
            panic!("money is a whole number");
        };
        money += n;
    }
    (bread, money)
}

#[test]
fn run_branches_records_its_parentage_and_runs_every_scenario_from_the_checkpoint_under_each_branch_seed()
 {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, &manifest, &catalogue).expect("valid");
    let mut model = Model::start(experiment.manifest.clone(), &catalogue).expect("starts");
    assert_eq!(model.step_days(3).1, None);
    let checkpoint = model.save().expect("saves");
    let parent = checkpoint
        .lines()
        .next()
        .and_then(|header| header.split(' ').nth(2))
        .expect("header checksum");

    let text = run_branches(&experiment, &checkpoint, "drought", 2, &catalogue).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("output is JSON");

    let seeds = [branch_seed("drought", 0), branch_seed("drought", 1)];
    let metadata = &output["metadata"];
    assert_eq!(metadata["parent"], parent);
    assert_eq!(metadata["branch_tick"], 3);
    assert_eq!(metadata["label"], "drought");
    assert_eq!(metadata["seeds"], json!(seeds));
    // Each scenario lists its parameter differences as {module, parameter, from, to}.
    let scenarios = metadata["scenarios"].as_array().expect("scenarios");
    assert_eq!(scenarios[0]["name"], "base");
    assert_eq!(scenarios[0]["changes"], json!([]));
    assert_eq!(scenarios[1]["name"], "big batches");
    assert_eq!(
        scenarios[1]["changes"],
        json!([{
            "module": "recipe",
            "parameter": "good_per_batch",
            "from": {"Integer": 1},
            "to": {"Integer": 6},
        }])
    );

    // Scenario, then branch, then absolute tick, then metric.
    let rows = output["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2 * 2 * 2 * 2);
    let mut expected = rows.iter();
    for scenario in ["base", "big batches"] {
        for seed in seeds {
            for tick in [5, 7] {
                for metric in ["bread", "money"] {
                    let row = expected.next().expect("row");
                    assert_eq!(row["scenario"], scenario);
                    assert_eq!(row["seed"], json!(seed));
                    assert_eq!(row["tick"], tick);
                    assert_eq!(row["metric"], metric);
                }
            }
        }
    }

    // The baseline's branch i is a plain branch under the same seed.
    for (i, seed) in seeds.into_iter().enumerate() {
        let mut plain = Model::branch(&checkpoint, &catalogue, seed).expect("branches");
        for tick in [5, 7] {
            plain.step_days(2);
            let (bread, money) = held(&plain);
            let value = |metric: &str| {
                rows.iter()
                    .find(|r| {
                        r["scenario"] == "base"
                            && r["seed"] == json!(seed)
                            && r["tick"] == tick
                            && r["metric"] == metric
                    })
                    .map(|r| r["value"].clone())
                    .unwrap_or_else(|| panic!("no row for branch {i}, tick {tick}, {metric}"))
            };
            assert_eq!(value("bread"), bread);
            assert_eq!(value("money"), money);
        }
    }
}

fn village() -> (Experiment, Vec<econlab_model::Module>) {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, &manifest, &catalogue).expect("valid");
    (experiment, catalogue)
}

#[test]
fn a_branched_run_with_no_branches_is_refused() {
    let (experiment, catalogue) = village();
    let mut model = Model::start(experiment.manifest.clone(), &catalogue).expect("starts");
    model.step_days(3);
    let checkpoint = model.save().expect("saves");
    let refused = run_branches(&experiment, &checkpoint, "drought", 0, &catalogue);
    assert_eq!(refused, Err(RunError::NoBranches));
}

#[test]
fn a_checkpoint_that_cannot_be_loaded_is_refused_naming_the_checkpoint_not_a_scenario() {
    let (experiment, catalogue) = village();
    for text in [
        "not a checkpoint",
        "econlab-checkpoint 1 0000000000000000\n{}",
    ] {
        let refused = run_branches(&experiment, text, "drought", 1, &catalogue);
        let Err(error @ RunError::Load { .. }) = refused else {
            panic!("expected a load error, got {refused:?}");
        };
        let message = error.to_string();
        assert!(message.contains("checkpoint"), "{message}");
        assert!(!message.contains("scenario ``"), "{message}");
    }
}

#[test]
fn the_metadata_lists_the_checkpoints_modules_not_the_experiments() {
    let (experiment, catalogue) = village();
    // growth-village swaps random_need for subsistence.
    let growth = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/growth-village.json"
    ))
    .expect("example manifest");
    let other = Experiment::from_text(&growth_experiment(), &growth, &catalogue).expect("valid");
    let mut model = Model::start(other.manifest.clone(), &catalogue).expect("starts");
    model.step_days(3);
    let checkpoint = model.save().expect("saves");

    let text = run_branches(&experiment, &checkpoint, "drought", 1, &catalogue).expect("runs");
    let output: Value = serde_json::from_str(&text).expect("output is JSON");
    let ids: Vec<&str> = output["metadata"]["modules"]
        .as_array()
        .expect("modules")
        .iter()
        .map(|m| m["id"].as_str().expect("id"))
        .collect();
    assert_eq!(
        ids,
        [
            "subsistence",
            "issued_money",
            "recipe",
            "adjusting_prices",
            "business",
            "population"
        ]
    );
    assert_eq!(output["metadata"]["modules"][0]["version"], 2);
}

fn growth_experiment() -> String {
    EXPERIMENT.replace("varied-village", "growth-village")
}
