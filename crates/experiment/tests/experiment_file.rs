use econlab_experiment::{Experiment, ExperimentError};
use econlab_mechanisms::catalogue;

mod common;
use common::firms_manifest;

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

#[test]
fn bad_stock_total_flow_and_where_metrics_are_refused_with_their_own_errors() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let prefix = &EXPERIMENT[..EXPERIMENT.find(r#""metrics""#).expect("metrics")];
    let hh = r#""entity_type": "household""#;
    type Expect = fn(&ExperimentError) -> bool;
    let flow_bad: Expect =
        |e| matches!(e, ExperimentError::BadFlow { metric, .. } if metric == "m");
    let bad_metric: Expect = |e| *e == ExperimentError::BadMetric("m".to_string());
    let where_not_allowed: Expect = |e| *e == ExperimentError::WhereNotAllowed("m".to_string());
    let unreadable: Expect = |e| matches!(e, ExperimentError::Unreadable(_));
    let resource: Expect = |e| *e == ExperimentError::UnknownResource("gold".to_string());
    let no_type: Expect = |e| *e == ExperimentError::UnknownEntityType("nobody".to_string());
    let no_property: Expect =
        |e| matches!(e, ExperimentError::UnknownProperty { property, .. } if property == "nope");
    let optional: Expect =
        |e| matches!(e, ExperimentError::OptionalProperty { property, .. } if property == "owner");
    // (what is wrong, the metric's JSON members after "name": "m", expected error)
    let cases: Vec<(&str, String, Expect)> = vec![
        ("count and stock", format!(r#""count": "household", "stock": {{{hh}, "resource": "bread"}}"#), bad_metric),
        ("stock and flow", format!(r#""stock": {{{hh}, "resource": "bread"}}, "flow": {{"change": "events"}}"#), bad_metric),
        ("stock of an unknown resource", format!(r#""stock": {{{hh}, "resource": "gold"}}"#), resource),
        ("flow of an unknown resource", r#""flow": {"change": "added", "resource": "gold"}"#.to_string(), resource),
        ("stock of an unknown type", r#""stock": {"entity_type": "nobody", "resource": "bread"}"#.to_string(), no_type),
        ("total of an unknown type", r#""total": {"entity_type": "nobody", "property": "unmet", "over": "end"}"#.to_string(), no_type),
        ("flow of an unknown type", r#""flow": {"change": "added", "resource": "bread", "entity_type": "nobody"}"#.to_string(), no_type),
        ("total of an unknown property", format!(r#""total": {{{hh}, "property": "nope", "over": "sum"}}"#), no_property),
        ("total of an optional property", r#""total": {"entity_type": "bakery", "property": "owner", "over": "end"}"#.to_string(), optional),
        ("where on an unknown property", r#""count": "household", "where": {"property": "nope", "at_least": 1}"#.to_string(), no_property),
        ("where on an optional property", r#""count": "bakery", "where": {"property": "owner", "at_least": 1}"#.to_string(), optional),
        ("total where on an unknown property", format!(r#""total": {{{hh}, "property": "unmet", "over": "end"}}, "where": {{"property": "nope"}}"#), no_property),
        ("increase of an unknown property", format!(r#""flow": {{"change": "increase", {hh}, "property": "nope"}}"#), no_property),
        ("increase without property", format!(r#""flow": {{"change": "increase", {hh}}}"#), flow_bad),
        ("increase with a resource", format!(r#""flow": {{"change": "increase", {hh}, "property": "money", "resource": "bread"}}"#), flow_bad),
        ("increase without entity_type", r#""flow": {"change": "increase", "property": "money"}"#.to_string(), flow_bad),
        ("added without resource", r#""flow": {"change": "added"}"#.to_string(), flow_bad),
        ("added with a property", r#""flow": {"change": "added", "resource": "bread", "property": "money"}"#.to_string(), flow_bad),
        ("events with a resource", r#""flow": {"change": "events", "resource": "bread"}"#.to_string(), flow_bad),
        ("events with a property", r#""flow": {"change": "events", "property": "money"}"#.to_string(), flow_bad),
        ("events with an entity_type", format!(r#""flow": {{"change": "events", {hh}}}"#), flow_bad),
        ("bad over", format!(r#""total": {{{hh}, "property": "unmet", "over": "weekly"}}"#), unreadable),
        ("bad change", r#""flow": {"change": "sideways", "resource": "bread"}"#.to_string(), unreadable),
        ("where on a flow", r#""flow": {"change": "added", "resource": "bread"}, "where": {"property": "unmet", "at_least": 1}"#.to_string(), where_not_allowed),
        ("where on a stock", format!(r#""stock": {{{hh}, "resource": "bread"}}, "where": {{"property": "unmet", "at_least": 1}}"#), where_not_allowed),
        ("sent without resource", r#""flow": {"change": "sent"}"#.to_string(), flow_bad),
        ("sent with a property", r#""flow": {"change": "sent", "resource": "bread", "property": "money"}"#.to_string(), flow_bad),
        ("used without resource", r#""flow": {"change": "used"}"#.to_string(), flow_bad),
        ("used with a property", r#""flow": {"change": "used", "resource": "bread", "property": "money"}"#.to_string(), flow_bad),
        ("where on a sent flow", r#""flow": {"change": "sent", "resource": "bread"}, "where": {"property": "unmet", "at_least": 1}"#.to_string(), where_not_allowed),
        ("where on a used flow", r#""flow": {"change": "used", "resource": "bread"}, "where": {"property": "unmet", "at_least": 1}"#.to_string(), where_not_allowed),
    ];
    for (what, members, expect) in cases {
        let text = format!(r#"{prefix}"metrics": [{{"name": "m", {members}}}]}}"#);
        match Experiment::from_text(&text, &manifest, &catalogue()) {
            Ok(_) => panic!("{what}: accepted"),
            Err(e) => assert!(expect(&e), "{what}: wrong error {e:?}"),
        }
    }
}

#[test]
fn a_where_with_no_bounds_or_with_at_least_above_at_most_is_refused_as_bad_where() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let prefix = &EXPERIMENT[..EXPERIMENT.find(r#""metrics""#).expect("metrics")];
    for (what, filter) in [
        ("no bounds", r#"{"property": "unmet"}"#),
        (
            "at_least above at_most",
            r#"{"property": "unmet", "at_least": 3, "at_most": 2}"#,
        ),
    ] {
        let text = format!(
            r#"{prefix}"metrics": [{{"name": "m", "count": "household", "where": {filter}}}]}}"#
        );
        assert_eq!(
            Experiment::from_text(&text, &manifest, &catalogue()).err(),
            Some(ExperimentError::BadWhere("m".to_string())),
            "{what}"
        );
    }
    // Equal bounds are a valid single value.
    let text = format!(
        r#"{prefix}"metrics": [{{"name": "m", "count": "household", "where": {{"property": "unmet", "at_least": 2, "at_most": 2}}}}]}}"#
    );
    assert!(Experiment::from_text(&text, &manifest, &catalogue()).is_ok());
}

#[test]
fn a_flow_on_an_event_kind_the_model_never_records_is_refused_naming_the_known_kinds() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let with_event = |event: &str| {
        format!(
            r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{{"name": "eaten", "flow": {{"change": "transferred", "resource": "bread", "event": "{event}"}}}}]
    }}"#
        )
    };
    let error =
        Experiment::from_text(&with_event("consme"), &manifest, &catalogue()).expect_err("refused");
    assert_eq!(
        error,
        ExperimentError::UnknownEvent {
            metric: "eaten".to_string(),
            event: "consme".to_string(),
            known: [
                "allocate", "assign", "consume", "expire", "produce", "rules", "setup", "work"
            ]
            .map(String::from)
            .to_vec(),
        }
    );
    let shown = error.to_string();
    for word in ["eaten", "consme", "consume"] {
        assert!(shown.contains(word), "{shown:?} lacks {word:?}");
    }
    for event in ["consume", "expire"] {
        let accepted = Experiment::from_text(&with_event(event), &manifest, &catalogue());
        assert!(accepted.is_ok(), "{event}: {:?}", accepted.err());
    }
}

#[test]
fn an_events_entry_no_model_records_is_refused_naming_the_known_kinds() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/trade-village.json"
    ))
    .expect("trade-village manifest");
    let with_events = |list: &str| {
        format!(
            r#"{{
      "manifest": "tests/trade-village.json",
      "days": 6, "every": 3,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [],
      "events": {list}
    }}"#
        )
    };
    let error = Experiment::from_text(&with_events(r#"["consme"]"#), &manifest, &catalogue())
        .expect_err("refused");
    assert_eq!(
        error,
        ExperimentError::UnknownEventsEntry {
            event: "consme".to_string(),
            known: [
                "allocate", "assign", "consume", "expire", "produce", "rules", "setup", "work"
            ]
            .map(String::from)
            .to_vec(),
        }
    );
    let shown = error.to_string();
    for word in ["consme", "consume"] {
        assert!(shown.contains(word), "{shown:?} lacks {word:?}");
    }
    for list in [r#"["consume"]"#, "[]"] {
        let accepted = Experiment::from_text(&with_events(list), &manifest, &catalogue());
        assert!(accepted.is_ok(), "{list}: {:?}", accepted.err());
    }
}

/// `firms_manifest` plus `reservation_wage` over one worker.
fn wage_modules_manifest() -> String {
    use econlab_kernel::{EntityType, Property, Value, ValueType};
    use econlab_model::{EntityGroup, ModuleUse};

    let property = |name: &str, value_type: ValueType, default: Value| Property {
        name: name.to_string(),
        value_type,
        optional: false,
        default: default.into(),
        unit: None,
        mutable: true,
    };
    let whole = |name: &str| {
        let kind = ValueType::Integer {
            min: Some(0),
            max: None,
        };
        property(name, kind, Value::Integer(0))
    };
    let mut manifest = firms_manifest();
    manifest.modules.push(ModuleUse {
        id: "reservation_wage".to_string(),
        version: 1,
        parameters: vec![
            ("worker".to_string(), Value::String("worker".to_string())),
            ("every".to_string(), Value::String("month".to_string())),
            ("cut_pct".to_string(), Value::Integer(10)),
        ],
    });
    manifest.entity_types.push(EntityType {
        name: "worker".to_string(),
        version: 1,
        properties: vec![
            whole("income"),
            whole("reservation_wage"),
            property("jobless", ValueType::Boolean, Value::Boolean(false)),
        ],
    });
    manifest.initial.push(EntityGroup {
        entity_type: "worker".to_string(),
        count: 1,
        values: vec![],
        stocks: vec![],
    });
    manifest.to_text()
}

#[test]
fn a_flow_on_the_vacancy_wage_or_reservation_wage_event_kind_is_accepted() {
    let manifest = wage_modules_manifest();
    for event in ["vacancy_wage", "reservation_wage"] {
        let text = format!(
            r#"{{
      "manifest": "unused",
      "days": 21, "every": 21,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{{"name": "m", "flow": {{"change": "events", "event": "{event}"}}}}]
    }}"#
        );
        let accepted = Experiment::from_text(&text, &manifest, &catalogue());
        assert!(accepted.is_ok(), "{event}: {:?}", accepted.err());
    }
}

#[test]
fn a_metrics_own_every_must_be_a_multiple_of_the_experiments_and_ids_only_goes_on_values() {
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest");
    let prefix = &EXPERIMENT[..EXPERIMENT.find(r#""metrics""#).expect("metrics")]
        .replace(r#""days": 30,"#, r#""days": 84, "every": 21,"#);
    let parse = |members: &str| {
        let text = format!(r#"{prefix}"metrics": [{{"name": "own", {members}}}]}}"#);
        Experiment::from_text(&text, &manifest, &catalogue())
    };
    // A multiple of the experiment's every (21) is accepted, whether or not it divides days (84).
    for every in [21, 42, 63] {
        assert!(
            parse(&format!(r#""count": "household", "every": {every}"#)).is_ok(),
            "every {every}"
        );
    }
    // Zero, and a number that is no multiple of 21, are refused, and the error names the metric
    // and the field.
    for every in [0, 30, 10] {
        let error = parse(&format!(r#""count": "household", "every": {every}"#))
            .err()
            .unwrap_or_else(|| panic!("every {every}: accepted"));
        let text = error.to_string();
        assert!(
            text.contains("own") && text.contains("every"),
            "every {every}: {text}"
        );
    }
    // `ids` is read by `values` alone: on a count it would be silently ignored, and an
    // `increases` metric always carries its ids.
    assert!(
        parse(r#""values": {"entity_type": "household", "property": "unmet"}, "ids": true"#)
            .is_ok()
    );
    for (what, members) in [
        ("a count", r#""count": "household", "ids": true"#),
        (
            "an increases",
            r#""increases": {"entity_type": "household", "property": "unmet"}, "ids": true"#,
        ),
    ] {
        let error = parse(members).expect_err(what);
        let text = error.to_string();
        assert!(
            text.contains("own") && text.contains("ids"),
            "ids on {what}: {text}"
        );
    }
}

#[test]
fn a_rule_override_switches_rules_off_to_equal_the_separate_nohoard_manifest() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship"
    );
    let read = |file: &str| {
        std::fs::read_to_string(format!("{dir}/{file}")).unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let base_text = read("model.json");
    let base = econlab_model::Manifest::from_text(&base_text).expect("flagship manifest");
    let mut expected =
        econlab_model::Manifest::from_text(&read("model-nohoard.json")).expect("nohoard manifest");
    expected.seed = 1;
    expected.name = "flagship village".to_string();

    // The hand-built expected manifest differs from the base in exactly the two rules' flags.
    let mut switched = base.clone();
    for rule in switched
        .rules
        .iter_mut()
        .filter(|r| r.id == "alarm" || r.id == "calm")
    {
        rule.active = false;
    }
    let mut seeded = base.clone();
    seeded.seed = 1;
    assert_ne!(expected, seeded);
    switched.seed = 1;
    assert_eq!(expected, switched);

    let experiment_text = r#"{
      "manifest": "model.json", "days": 30, "seeds": [1], "baseline": "base",
      "scenarios": [
        {"name": "base", "overrides": []},
        {"name": "nohoard", "overrides": [
          {"rule": "alarm", "field": "active", "value": {"Boolean": false}},
          {"rule": "calm", "field": "active", "value": {"Boolean": false}}
        ]}
      ],
      "sweeps": [],
      "metrics": [{"name": "households", "count": "household"}]
    }"#;
    let experiment = Experiment::from_text(experiment_text, &base_text, &catalogue())
        .expect("rule overrides are accepted");
    assert_eq!(
        experiment.manifest_for("nohoard", 1).expect("manifest"),
        expected
    );
}

#[test]
fn an_add_rule_override_appends_the_minimum_wage_rule_to_equal_the_separate_manifests() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship"
    );
    let read = |file: &str| {
        std::fs::read_to_string(format!("{dir}/{file}")).unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let base_text = read("model.json");
    let base = econlab_model::Manifest::from_text(&base_text).expect("flagship manifest");
    let mut scenarios = vec![serde_json::json!({"name": "base", "overrides": []})];
    let mut expecteds = vec![];
    for (name, file) in [
        ("minwage10", "model-minwage-10.json"),
        ("minwage40", "model-minwage-40.json"),
    ] {
        let separate_text = read(file);
        let json: serde_json::Value = serde_json::from_str(&separate_text).expect("json");
        let rule = json["rules"]
            .as_array()
            .and_then(|rules| rules.iter().find(|r| r["id"] == "minimum-wage"))
            .unwrap_or_else(|| panic!("{file}: no minimum-wage rule"))
            .clone();
        scenarios.push(serde_json::json!({"name": name, "overrides": [{"add_rule": rule}]}));

        let mut expected = econlab_model::Manifest::from_text(&separate_text).expect("manifest");
        expected.seed = 1;
        expected.name = "flagship village".to_string();
        // Name aside, the separate manifest is the base with that one rule appended.
        let mut appended = base.clone();
        appended.seed = 1;
        appended
            .rules
            .push(expected.rules.last().expect("rules").clone());
        assert_eq!(
            appended.rules.last().map(|r| r.id.as_str()),
            Some("minimum-wage")
        );
        assert_eq!(expected, appended, "{file}");
        expecteds.push((name, expected));
    }
    let experiment_text = serde_json::json!({
        "manifest": "model.json", "days": 30, "seeds": [1], "baseline": "base",
        "scenarios": scenarios, "sweeps": [],
        "metrics": [{"name": "households", "count": "household"}]
    })
    .to_string();
    let experiment = Experiment::from_text(&experiment_text, &base_text, &catalogue())
        .expect("add_rule overrides are accepted");
    for (name, expected) in expecteds {
        assert_eq!(
            experiment.manifest_for(name, 1).expect("manifest"),
            expected,
            "{name}"
        );
    }
}

#[test]
fn rule_overrides_set_priority_when_value_and_then_value_and_nothing_else() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship"
    );
    let base_text = std::fs::read_to_string(format!("{dir}/model.json")).expect("model.json");
    let base = econlab_model::Manifest::from_text(&base_text).expect("flagship manifest");
    let rule = |manifest: &econlab_model::Manifest| {
        manifest
            .rules
            .iter()
            .find(|r| r.id == "alarm")
            .expect("alarm")
            .clone()
    };
    let (priority, when, then) = (77, 78, 79);
    let before = rule(&base);
    assert!(before.priority != priority && before.when.value != when && before.then.value != then);

    let mut expected = base.clone();
    expected.seed = 1;
    let alarm = expected
        .rules
        .iter_mut()
        .find(|r| r.id == "alarm")
        .expect("alarm");
    alarm.priority = priority;
    alarm.when.value = when;
    alarm.then.value = then;

    let experiment_text = format!(
        r#"{{
      "manifest": "model.json", "days": 30, "seeds": [1], "baseline": "base",
      "scenarios": [
        {{"name": "base", "overrides": []}},
        {{"name": "tuned", "overrides": [
          {{"rule": "alarm", "field": "priority", "value": {{"Integer": {priority}}}}},
          {{"rule": "alarm", "field": "when.value", "value": {{"Integer": {when}}}}},
          {{"rule": "alarm", "field": "then.value", "value": {{"Integer": {then}}}}}
        ]}}
      ],
      "sweeps": [],
      "metrics": [{{"name": "households", "count": "household"}}]
    }}"#
    );
    let experiment = Experiment::from_text(&experiment_text, &base_text, &catalogue())
        .expect("rule field overrides are accepted");
    assert_eq!(
        experiment.manifest_for("tuned", 1).expect("manifest"),
        expected
    );
}
