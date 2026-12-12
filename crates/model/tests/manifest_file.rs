use econlab_kernel::Value;
use econlab_model::{EntityGroup, Manifest};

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
        "format", "name", "version", "engine", "modules", "absent", "entity_types", "resources",
        "initial", "calendar", "phases", "seed",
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
            .map(|(i, v)| (format!("v{i}"), v))
            .collect(),
        stocks: vec![("min".to_string(), i64::MIN), ("max".to_string(), i64::MAX)],
    }];

    let back = Manifest::from_text(&m.to_text()).unwrap();

    assert_eq!(back, m);
    assert_eq!(back.seed, u64::MAX);
    for (i, f) in floats.iter().enumerate() {
        let Value::Float(got) = back.initial[0].values[i + 2].1 else {
            panic!("value {i} is not a float");
        };
        assert_eq!(got.to_bits(), f.to_bits(), "float {f:e}");
    }
}
