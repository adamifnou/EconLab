use econlab_kernel::Value;
use econlab_model::{EntityGroup, GroupValue, Manifest, ManifestFileError};

mod common;
use common::bare_manifest;

#[test]
fn to_text_is_indented_json_with_format_first_then_fields_in_declared_order() {
    let text = bare_manifest().to_text();

    assert!(
        text.starts_with("{\n  \"format\": 1,\n  \"name\": \"bare\",\n"),
        "{text}"
    );
    let fields = [
        "format",
        "name",
        "version",
        "engine",
        "modules",
        "absent",
        "entity_types",
        "resources",
        "initial",
        "calendar",
        "phases",
        "seed",
    ];
    let at: Vec<usize> = fields
        .iter()
        .map(|f| {
            text.find(&format!("\n  \"{f}\":"))
                .unwrap_or_else(|| panic!("no top-level field {f}: {text}"))
        })
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "order: {at:?}");
    assert_eq!(text, bare_manifest().to_text());
}

#[test]
fn from_text_of_to_text_keeps_extreme_integers_seed_and_awkward_decimals_exactly() {
    let floats = [0.1, 1e-300, f64::MAX, 5e-324, -0.0, f64::MIN_POSITIVE];
    let mut m = bare_manifest();
    m.seed = u64::MAX;
    m.initial = vec![EntityGroup {
        entity_type: "person".to_string(),
        count: 1,
        values: [Value::Integer(i64::MIN), Value::Integer(i64::MAX)]
            .into_iter()
            .chain(floats.map(Value::Float))
            .enumerate()
            .map(|(i, v)| (format!("v{i}"), v.into()))
            .collect(),
        stocks: vec![("min".to_string(), i64::MIN), ("max".to_string(), i64::MAX)],
    }];

    let back = Manifest::from_text(&m.to_text()).unwrap();

    assert_eq!(back, m);
    assert_eq!(back.seed, u64::MAX);
    for (i, f) in floats.iter().enumerate() {
        let GroupValue::Plain(Value::Float(got)) = back.initial[0].values[i + 2].1 else {
            panic!("value {i} is not a float");
        };
        assert_eq!(got.to_bits(), f.to_bits(), "float {f:e}");
    }
}

fn refused(text: &str) -> ManifestFileError {
    Manifest::from_text(text).unwrap_err()
}

fn with_group() -> Manifest {
    let mut m = bare_manifest();
    m.initial = vec![EntityGroup {
        entity_type: "person".to_string(),
        count: 1,
        values: vec![],
        stocks: vec![],
    }];
    m
}

#[test]
fn text_that_is_not_json_is_refused_with_line_and_column() {
    // Cut off on line 3, after `"name": `.
    let error = refused("{\n  \"format\": 1,\n  \"name\": ");
    let ManifestFileError::NotJson { line, column, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!((line, column), (3, 10));
    assert!(error.to_string().contains("line 3"), "{error}");
    assert_eq!(error.to_string().matches("line 3").count(), 1, "{error}");
    assert!(error.to_string().contains("column 10"), "{error}");

    // A stray comma before the closing brace, at column 14.
    let error = refused("{\"format\": 1,}");
    let ManifestFileError::NotJson { line, column, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!((line, column), (1, 14));
    assert!(error.to_string().contains("column 14"), "{error}");

    assert!(matches!(refused(""), ManifestFileError::NotJson { .. }));
}

#[test]
fn a_missing_or_non_whole_format_is_refused_as_no_format() {
    let text = bare_manifest().to_text();
    let without = text.replace("  \"format\": 1,\n", "");
    assert_eq!(refused(&without), ManifestFileError::NoFormat);
    for bad in ["\"1\"", "1.5", "null", "true", "-1"] {
        let edited = text.replace("\"format\": 1", &format!("\"format\": {bad}"));
        assert_eq!(refused(&edited), ManifestFileError::NoFormat, "{bad}");
    }
    assert!(refused(&without).to_string().contains("format"));
}

#[test]
fn another_format_is_refused_naming_the_one_this_engine_reads() {
    let text = bare_manifest()
        .to_text()
        .replace("\"format\": 1", "\"format\": 2");
    let error = refused(&text);
    assert_eq!(
        error,
        ManifestFileError::UnsupportedFormat { found: 2, reads: 1 }
    );
    assert!(error.to_string().contains("format 1"), "{error}");
    assert!(error.to_string().contains('2'), "{error}");
}

#[test]
fn a_wrong_shape_is_refused_naming_the_field() {
    let text = bare_manifest().to_text();
    let cases = [
        (
            "unknown field",
            text.replace("\"seed\": 42", "\"seed\": 42,\n  \"colour\": 1"),
            "colour",
        ),
        (
            "missing field",
            text.replace(",\n  \"seed\": 42", ""),
            "seed",
        ),
        (
            "repeated field",
            text.replace(
                "\"name\": \"bare\",",
                "\"name\": \"bare\",\n  \"name\": \"again\",",
            ),
            "name",
        ),
        (
            "wrong type",
            text.replace("\"seed\": 42", "\"seed\": \"42\""),
            "seed",
        ),
        (
            "negative seed",
            text.replace("\"seed\": 42", "\"seed\": -1"),
            "seed",
        ),
        (
            "wrong type in a group",
            with_group()
                .to_text()
                .replace("\"count\": 1", "\"count\": \"1\""),
            "count",
        ),
        (
            "missing field in a group",
            with_group().to_text().replace("\"count\": 1,", ""),
            "count",
        ),
    ];
    for (what, edited, field) in cases {
        let error = refused(&edited);
        let ManifestFileError::WrongShape(message) = &error else {
            panic!("{what}: {error:?}");
        };
        assert!(message.contains(field), "{what}: {message}");
        assert!(error.to_string().contains(field), "{what}: {error}");
    }
}

#[test]
fn text_that_is_not_an_object_is_refused_as_a_wrong_shape_saying_so() {
    for text in ["[2]", "[1]", "[]", "null", "5", "\"x\""] {
        let error = refused(text);
        assert!(
            matches!(error, ManifestFileError::WrongShape(_)),
            "{text}: {error:?}"
        );
        let message = error.to_string();
        assert!(message.contains("object"), "{text}: {message}");
        assert!(!message.contains("Probe"), "{text}: {message}");
    }
}

#[test]
fn a_repeated_format_field_is_refused_as_a_wrong_shape_naming_it() {
    let text = bare_manifest()
        .to_text()
        .replace("\"format\": 1,", "\"format\": 1,\n  \"format\": 1,");
    let error = refused(&text);
    let ManifestFileError::WrongShape(message) = &error else {
        panic!("{error:?}");
    };
    assert!(message.contains("format"), "{message}");
}

#[test]
fn a_spread_in_a_starting_group_reads_and_writes_back_to_the_same_text() {
    let spread = concat!(
        "\"values\": [\n",
        "        [\n",
        "          \"home\",\n",
        "          {\n",
        "            \"Spread\": {\n",
        "              \"entity_type\": \"household\",\n",
        "              \"first\": 0,\n",
        "              \"over\": 1000\n",
        "            }\n",
        "          }\n",
        "        ]\n",
        "      ]"
    );
    let text = with_group().to_text().replace("\"values\": []", spread);
    assert!(text.contains("\"Spread\""), "{text}");

    let back = Manifest::from_text(&text).unwrap();

    assert_eq!(back.to_text(), text);
}

#[test]
fn a_manifest_with_rules_reads_and_writes_back_the_same_bytes() {
    let plain = bare_manifest().to_text();
    let tail = "  \"seed\": 42\n}";
    assert!(plain.contains(tail), "{plain}");
    let rules = concat!(
        "  \"seed\": 42,\n",
        "  \"rules\": [\n",
        "    {\n",
        "      \"id\": \"minimum-hours\",\n",
        "      \"name\": \"Minimum hours\",\n",
        "      \"description\": \"Nobody works fewer than 4 hours.\",\n",
        "      \"active\": true,\n",
        "      \"phase\": \"planning\",\n",
        "      \"priority\": 0,\n",
        "      \"policy\": \"priority\",\n",
        "      \"entity_type\": \"household\",\n",
        "      \"when\": {\n",
        "        \"property\": \"hours\",\n",
        "        \"compare\": \"<\",\n",
        "        \"value\": 4\n",
        "      },\n",
        "      \"then\": {\n",
        "        \"property\": \"hours\",\n",
        "        \"action\": \"at_least\",\n",
        "        \"value\": 4\n",
        "      }\n",
        "    }\n",
        "  ]\n}"
    );
    let text = plain.replace(tail, rules);

    let manifest = Manifest::from_text(&text).unwrap();

    assert_eq!(manifest.to_text(), text);
}

#[test]
fn a_purpose_reads_and_writes_back_and_no_purpose_stays_out_of_the_text() {
    let plain = bare_manifest().to_text();
    assert!(!plain.contains("\"purpose\""), "{plain}");
    let loaded = Manifest::from_text(&plain).unwrap();
    assert_eq!(loaded.purpose, None);
    assert_eq!(loaded.to_text(), plain);

    let with_purpose = plain.replacen(
        "\"name\": \"bare\",\n",
        "\"name\": \"bare\",\n  \"purpose\": \"Show a bare model.\",\n",
        1,
    );
    assert_ne!(with_purpose, plain);
    let loaded = Manifest::from_text(&with_purpose).unwrap();
    assert_eq!(loaded.purpose.as_deref(), Some("Show a bare model."));
    let saved = loaded.to_text();
    assert!(
        saved.contains("\"purpose\": \"Show a bare model.\""),
        "{saved}"
    );
    assert_eq!(Manifest::from_text(&saved).unwrap(), loaded);
}
