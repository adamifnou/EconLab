//! Reading a saved checkpoint strictly: right checksum, wrong JSON.

use econlab_kernel::{EntityType, Property, Resource, ResourceNature, Value, ValueType};
use econlab_model::{EntityGroup, LoadError, Manifest, Model, Module, ModuleUse, Parameter};

mod common;
use common::{bare_manifest, module};

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A body under a correct header.
fn resealed(body: &str) -> String {
    format!(
        "econlab-checkpoint 1 {:016x}\n{body}",
        fnv1a(body.as_bytes())
    )
}

fn property(name: &str, value_type: ValueType, default: Value, unit: Option<&str>) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: true,
        default,
        unit: unit.map(str::to_string),
        mutable: true,
    }
}

fn catalogue() -> Vec<Module> {
    vec![Module {
        parameters: vec![
            Parameter {
                name: "flag".to_string(),
                value_type: ValueType::Boolean,
                default: None,
                unit: None,
            },
            Parameter {
                name: "count".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(10),
                },
                default: Some(Value::Integer(3)),
                unit: Some("sheep".to_string()),
            },
        ],
        ..module("rich", |_| Ok(()))
    }]
}

/// A manifest that uses a little of everything.
fn rich_manifest() -> Manifest {
    let int = |min, max| ValueType::Integer { min, max };
    let float = |min, max| ValueType::Float { min, max };
    let properties = vec![
        property("flag", ValueType::Boolean, Value::Boolean(false), None),
        property(
            "count",
            int(Some(0), Some(100)),
            Value::Integer(7),
            Some("sheep"),
        ),
        property("big", int(None, None), Value::Integer(0), None),
        property("low", int(Some(-5), None), Value::Integer(0), None),
        property("high", int(None, Some(5)), Value::Integer(0), None),
        property(
            "ratio",
            float(Some(0.0), Some(1.0)),
            Value::Float(0.5),
            Some("share"),
        ),
        property("free", float(None, None), Value::Float(-0.0), None),
        property("half", float(Some(0.0), None), Value::Float(0.0), None),
        property(
            "label",
            ValueType::String,
            Value::String("x".to_string()),
            None,
        ),
        property(
            "kind",
            ValueType::Enumeration {
                allowed: vec!["a".to_string(), "b".to_string()],
            },
            Value::Enumeration("a".to_string()),
            None,
        ),
        property("link", ValueType::Reference, Value::Null, None),
    ];
    let resource = |name: &str, storable| Resource {
        name: name.to_string(),
        unit: "gram".to_string(),
        nature: ResourceNature::Consumable,
        storable,
        transformable: true,
        transferable: true,
        location_dependent: false,
    };
    let group = |count, values: Vec<(&str, Value)>, stocks: Vec<(&str, i64)>| EntityGroup {
        entity_type: "Thing".to_string(),
        count,
        values: values
            .into_iter()
            .map(|(n, v)| (n.to_string(), v))
            .collect(),
        stocks: stocks
            .into_iter()
            .map(|(n, a)| (n.to_string(), a))
            .collect(),
    };
    Manifest {
        modules: vec![ModuleUse {
            id: "rich".to_string(),
            version: 1,
            parameters: vec![("flag".to_string(), Value::Boolean(true))],
        }],
        entity_types: vec![EntityType {
            name: "Thing".to_string(),
            version: 1,
            properties,
        }],
        resources: vec![resource("gloop", true), resource("wibble", false)],
        initial: vec![
            group(
                2,
                vec![
                    ("count", Value::Integer(5)),
                    ("label", Value::String("q\"\n".to_string())),
                ],
                vec![("gloop", 3), ("wibble", 2)],
            ),
            group(1, vec![], vec![]),
        ],
        ..bare_manifest()
    }
}

/// Every object in the document, as the path of keys and indexes that leads to it.
fn object_paths(value: &serde_json::Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    match value {
        serde_json::Value::Object(map) => {
            out.push(path.clone());
            for (key, child) in map {
                path.push(key.clone());
                object_paths(child, path, out);
                path.pop();
            }
        }
        serde_json::Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                path.push(i.to_string());
                object_paths(child, path, out);
                path.pop();
            }
        }
        _ => {}
    }
}

fn at<'a>(root: &'a mut serde_json::Value, path: &[String]) -> &'a mut serde_json::Value {
    path.iter().fold(root, |node, step| match node {
        serde_json::Value::Object(map) => map.get_mut(step).unwrap(),
        serde_json::Value::Array(items) => &mut items[step.parse::<usize>().unwrap()],
        _ => unreachable!(),
    })
}

/// `None` if the text was refused as unreadable, naming `needle` if one is given; else why not.
fn judge(text: &str, needle: Option<&str>) -> Option<String> {
    match Model::load(text, &catalogue()) {
        Err(LoadError::Unreadable(message)) => match needle {
            Some(n) if !message.contains(n) => {
                Some(format!("refused without naming it: {message}"))
            }
            _ => None,
        },
        Err(other) => Some(format!("refused as the wrong kind of error: {other:?}")),
        Ok(_) => Some("accepted".to_string()),
    }
}

#[test]
fn a_right_checksum_does_not_save_json_with_unknown_repeated_or_missing_fields() {
    let mut model = Model::start(rich_manifest(), &catalogue()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
    }
    let saved = model.save().unwrap();
    let body = saved.split_once('\n').unwrap().1.to_string();
    // The unedited body, resealed, must load, so each edit below is what gets it refused.
    assert!(Model::load(&resealed(&body), &catalogue()).is_ok());

    let root: serde_json::Value = serde_json::from_str(&body).unwrap();
    let mut paths = vec![];
    object_paths(&root, &mut vec![], &mut paths);
    let mut bad: Vec<String> = vec![];
    let mut tried = 0;
    let mut check = |what: String, text: String, needle: Option<&str>| {
        tried += 1;
        if let Some(problem) = judge(&text, needle) {
            bad.push(format!("{what}: {problem}"));
        }
    };

    let mut names = std::collections::BTreeSet::new();
    for path in &paths {
        let mut doc = root.clone();
        let keys: Vec<String> = at(&mut doc, path)
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        // A tag like {"Integer":3} has one key: its refusal need not name a field.
        let named = keys.len() > 1;
        let place = format!("/{}", path.join("/"));
        for key in &keys {
            names.insert(key.clone());
            let mut edited = root.clone();
            at(&mut edited, path).as_object_mut().unwrap().remove(key);
            let needle = named.then_some(key.as_str());
            check(
                format!("remove {key} at {place}"),
                resealed(&edited.to_string()),
                needle,
            );
        }
        let mut edited = root.clone();
        at(&mut edited, path)
            .as_object_mut()
            .unwrap()
            .insert("surprise".to_string(), serde_json::Value::Null);
        let needle = named.then_some("surprise");
        check(
            format!("add surprise at {place}"),
            resealed(&edited.to_string()),
            needle,
        );
    }

    // The re-serialised body is what the edits above start from; repeats edit its text.
    let text = root.to_string();
    for name in &names {
        let pattern = format!("\"{name}\":");
        for (start, _) in text.match_indices(&pattern) {
            let value_at = start + pattern.len();
            let mut values = serde_json::Deserializer::from_str(&text[value_at..])
                .into_iter::<serde_json::Value>();
            values.next().unwrap().unwrap();
            let end = value_at + values.byte_offset();
            let entry = &text[start..end];
            let edited = format!("{}{entry},{}", &text[..start], &text[start..]);
            check(
                format!("repeat {name} at byte {start}"),
                resealed(&edited),
                None,
            );
        }
    }

    for (what, edited) in [
        ("trailing text", format!("{text} x")),
        ("a second object", format!("{text}{{}}")),
        ("an array", "[]".to_string()),
        ("null", "null".to_string()),
        ("a number", "42".to_string()),
        ("a string", "\"s\"".to_string()),
        ("nothing", String::new()),
    ] {
        check(what.to_string(), resealed(&edited), None);
    }

    assert!(tried > 200, "only {tried} edits tried");
    assert!(
        bad.is_empty(),
        "{} of {tried} edits were not refused as Unreadable:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
