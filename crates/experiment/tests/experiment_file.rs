use econlab_experiment::{Experiment, ExperimentError};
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

#[test]
fn every_refusal_is_an_error_whose_text_names_the_offending_thing() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let override_target = r#""module": "recipe", "parameter": "good_per_batch", "value""#;
    let sweep_target = r#""module": "recipe", "parameter": "good_per_batch", "values""#;
    // (what is wrong, text to replace, replacement, word the error must contain)
    let cases = [
        (
            "unknown override module",
            override_target,
            r#""module": "no_such_module", "parameter": "good_per_batch", "value""#,
            "no_such_module",
        ),
        (
            "unknown override parameter",
            override_target,
            r#""module": "recipe", "parameter": "no_such_parameter", "value""#,
            "no_such_parameter",
        ),
        (
            "override value refused",
            r#"{"Integer": 6}"#,
            r#"{"String": "six"}"#,
            "good_per_batch",
        ),
        (
            "unknown sweep module",
            sweep_target,
            r#""module": "no_such_module", "parameter": "good_per_batch", "values""#,
            "no_such_module",
        ),
        (
            "unknown sweep parameter",
            sweep_target,
            r#""module": "recipe", "parameter": "no_such_parameter", "values""#,
            "no_such_parameter",
        ),
        (
            "sweep value refused",
            r#"[{"Integer": 3}, {"Integer": 5}]"#,
            r#"[{"String": "three"}, {"Integer": 5}]"#,
            "good_per_batch",
        ),
        (
            "unknown entity type in count",
            r#""count": "household""#,
            r#""count": "ghost""#,
            "ghost",
        ),
        (
            "unknown entity type in distribution",
            r#""entity_type": "household""#,
            r#""entity_type": "ghost""#,
            "ghost",
        ),
        (
            "unknown property",
            r#""property": "unmet""#,
            r#""property": "nonesuch""#,
            "nonesuch",
        ),
        (
            "non-whole-number property",
            r#""entity_type": "household", "property": "unmet""#,
            r#""entity_type": "bakery", "property": "owner""#,
            "owner",
        ),
        ("no seeds", "[1, 2, 3]", "[]", "seeds"),
        ("repeated seed", "[1, 2, 3]", "[1, 2, 2]", "2"),
        (
            "repeated scenario name",
            r#""big batches""#,
            r#""base""#,
            "base",
        ),
        (
            "scenario name repeated by a sweep",
            r#""big batches""#,
            r#""batch=3""#,
            "batch=3",
        ),
        (
            "unknown baseline",
            r#""baseline": "base""#,
            r#""baseline": "nobody""#,
            "nobody",
        ),
        ("zero days", r#""days": 30"#, r#""days": 0"#, "days"),
        (
            "unknown field",
            r#""days": 30,"#,
            r#""days": 30, "colour": "red","#,
            "colour",
        ),
        (
            "metric with both count and distribution",
            r#"{"name": "households", "count": "household"}"#,
            r#"{"name": "tally", "count": "household", "distribution": {"entity_type": "household", "property": "unmet"}}"#,
            "tally",
        ),
        (
            "metric with neither count nor distribution",
            r#"{"name": "households", "count": "household"}"#,
            r#"{"name": "tally"}"#,
            "tally",
        ),
        (
            "repeated metric name",
            "{\"name\": \"households\", \"count\": \"household\"},\n    {\"name\": \"unmet\", \"distribution\"",
            "{\"name\": \"twin\", \"count\": \"household\"},\n    {\"name\": \"twin\", \"distribution\"",
            "twin",
        ),
        (
            "row names that collide after expansion",
            r#"{"name": "households", "count": "household"}"#,
            r#"{"name": "unmet.mean", "count": "household"}"#,
            "unmet.mean",
        ),
    ];
    for (what, from, to, word) in cases {
        assert!(
            EXPERIMENT.contains(from),
            "{what}: bad case, text not found"
        );
        let text = EXPERIMENT.replacen(from, to, 1);
        match Experiment::from_text(&text, &manifest, &catalogue()) {
            Ok(_) => panic!("{what}: accepted"),
            Err(e) => {
                let shown = e.to_string();
                assert!(shown.contains(word), "{what}: {shown:?} lacks {word:?}");
            }
        }
    }
}

#[test]
fn a_distribution_over_an_optional_property_is_refused() {
    let mut manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/varied-village.json"
        ))
        .expect("example manifest"),
    )
    .expect("manifest JSON");
    let household = manifest["entity_types"]
        .as_array_mut()
        .expect("entity types")
        .iter_mut()
        .find(|e| e["name"] == "household")
        .expect("household");
    let unmet = household["properties"]
        .as_array_mut()
        .expect("properties")
        .iter_mut()
        .find(|p| p["name"] == "unmet")
        .expect("unmet");
    unmet["optional"] = serde_json::json!(true);
    let manifest = manifest.to_string();
    match Experiment::from_text(EXPERIMENT, &manifest, &catalogue()) {
        Ok(_) => panic!("accepted a distribution over an optional property"),
        Err(e) => {
            let shown = e.to_string();
            assert!(shown.contains("unmet"), "{shown}");
            // The metric check must refuse it, not a module failing to install.
            assert!(
                !shown.contains("install") && !shown.contains("scenario"),
                "{shown}"
            );
        }
    }
}

#[test]
fn sampling_interval_of_zero_or_not_dividing_the_days_is_refused_with_its_own_error() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let with = |days: u32, every: u32| {
        let text = EXPERIMENT.replacen(
            r#""days": 30,"#,
            &format!(r#""days": {days}, "every": {every},"#),
            1,
        );
        Experiment::from_text(&text, &manifest, &catalogue())
    };
    assert!(matches!(with(30, 0), Err(ExperimentError::ZeroEvery)));
    assert!(matches!(
        with(7, 3),
        Err(ExperimentError::DaysNotMultiple { days: 7, every: 3 })
    ));
    assert!(with(6, 3).is_ok());
}
