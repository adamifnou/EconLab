//! Reading a saved checkpoint strictly: right checksum, wrong JSON.

use econlab_kernel::{
    EntityType, Process, Property, Resource, ResourceNature, Status, Value, ValueType,
};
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

/// The rich manifest with an extra type, and entities that end and are archived on days 1 and 2.
fn lifecycle_manifest() -> Manifest {
    let mut manifest = rich_manifest();
    manifest.entity_types.push(EntityType {
        name: "Stuff".to_string(),
        version: 1,
        properties: vec![Property {
            optional: false,
            ..property(
                "w",
                ValueType::Integer {
                    min: None,
                    max: None,
                },
                Value::Integer(1),
                None,
            )
        }],
    });
    // Entities 0 and 1 hold stock; 2 and 3 are things without any; 4 is stuff.
    manifest.initial[1].count = 2;
    manifest.initial.push(EntityGroup {
        entity_type: "Stuff".to_string(),
        count: 1,
        values: vec![],
        stocks: vec![],
    });
    manifest
}

fn lifecycle_catalogue() -> Vec<Module> {
    let mut catalogue = catalogue();
    catalogue[0].install = |setup| {
        let ids: Vec<_> = setup.world().entity_ids().collect();
        let run: Box<dyn Fn(&mut econlab_kernel::Tick<'_>) -> common::Installed> =
            Box::new(move |tick| {
                let day = tick.number();
                let mut tx = tick.begin("lifecycle", None, &[], &[])?;
                match day {
                    1 => {
                        tx.set_property(ids[0], "link", Value::Reference(ids[2]))?;
                        tx.set_status(ids[2], Status::Ended)?;
                        tx.set_status(ids[3], Status::Ended)?;
                    }
                    2 => tx.set_status(ids[3], Status::Archived)?,
                    _ => return Ok(()),
                }
                tx.commit()?;
                Ok(())
            });
        setup.add_process(Process {
            name: "lifecycle".to_string(),
            phase: "first".to_string(),
            every: "day".to_string(),
            offset: 0,
            run,
        });
        Ok(())
    };
    catalogue
}

type Edit = Box<dyn Fn(&mut serde_json::Value)>;

fn case(
    name: &str,
    needles: &[&str],
    edit: impl Fn(&mut serde_json::Value) + 'static,
) -> (String, Vec<String>, Edit) {
    (
        name.to_string(),
        needles.iter().map(|n| n.to_string()).collect(),
        Box::new(edit),
    )
}

/// Refused as a bad state, without a panic, with a message naming each needle.
fn judge_state(text: &str, needles: &[String]) -> Option<String> {
    let loaded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Model::load(text, &lifecycle_catalogue()).err()
    }));
    match loaded {
        Err(_) => Some("panicked".to_string()),
        Ok(None) => Some("accepted".to_string()),
        Ok(Some(LoadError::Restore(error))) => {
            let message = error.to_string();
            let missing: Vec<_> = needles
                .iter()
                .filter(|n| !message.contains(n.as_str()))
                .collect();
            (!missing.is_empty()).then(|| format!("message {message:?} lacks {missing:?}"))
        }
        Ok(Some(other)) => Some(format!("wrong kind of error: {other:?}")),
    }
}

fn state_cases() -> Vec<(String, Vec<String>, Edit)> {
    use serde_json::{Value as J, json};
    let mut cases = vec![];
    let ghost_type = json!({"name": "Ghost", "properties": []});
    cases.push(case("unknown type", &["Ghost"], move |s| {
        s["state"]["types"]
            .as_array_mut()
            .unwrap()
            .push(ghost_type.clone());
    }));
    cases.push(case("registered type missing", &["Stuff"], |s| {
        s["state"]["types"].as_array_mut().unwrap().remove(1);
    }));
    cases.push(case("type listed twice", &["Thing"], |s| {
        let first = s["state"]["types"][0].clone();
        s["state"]["types"].as_array_mut().unwrap().push(first);
    }));
    cases.push(case("property renamed", &["Thing"], |s| {
        s["state"]["types"][0]["properties"][1] = json!("kount");
    }));
    cases.push(case("property missing", &["Thing"], |s| {
        s["state"]["types"][0]["properties"]
            .as_array_mut()
            .unwrap()
            .pop();
    }));
    cases.push(case("property extra", &["Thing"], |s| {
        s["state"]["types"][0]["properties"]
            .as_array_mut()
            .unwrap()
            .push(json!("extra"));
    }));
    cases.push(case("properties reordered", &["Thing"], |s| {
        s["state"]["types"][0]["properties"]
            .as_array_mut()
            .unwrap()
            .swap(0, 1);
    }));

    cases.push(case("entity of unknown type", &["Ghost"], |s| {
        s["state"]["entities"][3]["entity_type"] = json!("Ghost");
    }));
    cases.push(case("entity with too few values", &["3"], |s| {
        s["state"]["entities"][3]["values"]
            .as_array_mut()
            .unwrap()
            .pop();
    }));
    cases.push(case("entity with too many values", &["3"], |s| {
        s["state"]["entities"][3]["values"]
            .as_array_mut()
            .unwrap()
            .push(json!("Null"));
    }));
    let names = [
        "flag", "count", "big", "low", "high", "ratio", "free", "half", "label", "kind", "link",
    ];
    let wrong = [
        json!({"Integer": 1}),
        json!({"String": "s"}),
        json!({"String": "s"}),
        json!({"String": "s"}),
        json!({"String": "s"}),
        json!({"Integer": 1}),
        json!({"Integer": 1}),
        json!({"Integer": 1}),
        json!({"Integer": 1}),
        json!({"String": "a"}),
        json!({"Integer": 1}),
    ];
    for (i, (name, bad)) in names.iter().zip(wrong).enumerate() {
        cases.push(case(
            &format!("wrong kind of value for {name}"),
            &[name, "3"],
            move |s| {
                s["state"]["entities"][3]["values"][i] = bad.clone();
            },
        ));
    }
    let out_of_range: [(usize, J, &str); 7] = [
        (1, json!({"Integer": 101}), "count"),
        (1, json!({"Integer": -1}), "count"),
        (3, json!({"Integer": -6}), "low"),
        (4, json!({"Integer": 6}), "high"),
        (5, json!({"Float": 1.5}), "ratio"),
        (5, json!({"Float": -0.5}), "ratio"),
        (7, json!({"Float": -1.0}), "half"),
    ];
    for (i, bad, name) in out_of_range {
        cases.push(case(
            &format!("{name} out of range: {bad}"),
            &[name, "3"],
            move |s| {
                s["state"]["entities"][3]["values"][i] = bad.clone();
            },
        ));
    }
    cases.push(case("enumeration not allowed", &["kind", "3"], |s| {
        s["state"]["entities"][3]["values"][9] = json!({"Enumeration": "c"});
    }));
    cases.push(case("null where not optional", &["w", "4"], |s| {
        s["state"]["entities"][4]["values"][0] = json!("Null");
    }));
    cases.push(case("reference to nobody", &["link", "3"], |s| {
        s["state"]["entities"][3]["values"][10] = json!({"Reference": 99});
    }));
    cases.push(case("created after the saved tick", &["3"], |s| {
        s["state"]["entities"][3]["created_at"] = json!(4);
    }));

    let ghost = json!({"name": "ghost", "inflows": 0, "outflows": 0, "stocks": []});
    cases.push(case("unknown resource", &["ghost"], move |s| {
        s["state"]["resources"]
            .as_array_mut()
            .unwrap()
            .push(ghost.clone());
    }));
    cases.push(case("registered resource missing", &["wibble"], |s| {
        s["state"]["resources"].as_array_mut().unwrap().remove(1);
    }));
    cases.push(case("resource listed twice", &["gloop"], |s| {
        let first = s["state"]["resources"][0].clone();
        s["state"]["resources"].as_array_mut().unwrap().push(first);
    }));
    let gloop = |stocks: J, inflows: i64, outflows: i64| {
        move |s: &mut J| {
            let g = &mut s["state"]["resources"][0];
            g["stocks"] = stocks.clone();
            g["inflows"] = json!(inflows);
            g["outflows"] = json!(outflows);
        }
    };
    cases.push(case(
        "negative stock balanced by another",
        &["gloop"],
        gloop(json!([[0, -1], [1, 7]]), 6, 0),
    ));
    cases.push(case(
        "stocks above the totals",
        &["gloop"],
        gloop(json!([[0, 3], [1, 4]]), 6, 0),
    ));
    cases.push(case(
        "stocks below the totals",
        &["gloop"],
        gloop(json!([[0, 3], [1, 2]]), 6, 0),
    ));
    cases.push(case(
        "inflows changed",
        &["gloop"],
        gloop(json!([[0, 3], [1, 3]]), 7, 0),
    ));
    cases.push(case(
        "outflows changed",
        &["gloop"],
        gloop(json!([[0, 3], [1, 3]]), 6, 1),
    ));
    cases.push(case(
        "negative flows with the right difference",
        &["gloop"],
        gloop(json!([[0, 3], [1, 3]]), -4, -10),
    ));
    cases.push(case(
        "stocks summing above i64::MAX",
        &["gloop"],
        gloop(json!([[0, i64::MAX], [1, i64::MAX]]), i64::MAX, 0),
    ));
    cases.push(case("non-storable stock", &["wibble"], |s| {
        let w = &mut s["state"]["resources"][1];
        w["stocks"] = json!([[0, 1]]);
        w["inflows"] = json!(5);
    }));
    cases.push(case(
        "stock held by an ended entity",
        &["gloop", "2"],
        gloop(json!([[0, 3], [1, 3], [2, 1]]), 7, 0),
    ));
    cases.push(case(
        "stock held by an archived entity",
        &["gloop", "3"],
        gloop(json!([[0, 3], [1, 3], [3, 1]]), 7, 0),
    ));
    cases.push(case(
        "stock held by nobody",
        &["99"],
        gloop(json!([[0, 3], [1, 3], [99, 1]]), 7, 0),
    ));
    cases.push(case(
        "stock held by entity u64::MAX",
        &["18446744073709551615"],
        gloop(json!([[0, 3], [1, 3], [u64::MAX, 1]]), 7, 0),
    ));
    cases.push(case(
        "same entity twice in one resource",
        &["gloop"],
        gloop(json!([[0, 1], [0, 2], [1, 3]]), 6, 0),
    ));
    cases
}

#[test]
fn a_right_checksum_does_not_save_a_state_the_simulation_would_refuse() {
    let mut model = Model::start(lifecycle_manifest(), &lifecycle_catalogue()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
    }
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.world().status(ids[2]), Ok(Status::Ended));
    assert_eq!(model.world().status(ids[3]), Ok(Status::Archived));
    let saved = model.save().unwrap();
    let body: serde_json::Value = serde_json::from_str(saved.split_once('\n').unwrap().1).unwrap();

    // Controls: the unedited body loads, and so does a reference to an ended entity.
    let loaded = Model::load(&resealed(&body.to_string()), &lifecycle_catalogue()).unwrap();
    assert_eq!(loaded.tick(), 3);
    assert_eq!(
        loaded.world().property(ids[0], "link"),
        Ok(Value::Reference(ids[2]))
    );

    let mut bad = vec![];
    let cases = state_cases();
    let total = cases.len();
    for (name, needles, edit) in cases {
        let mut edited = body.clone();
        edit(&mut edited);
        assert_ne!(edited, body, "{name}: the edit changed nothing");
        if let Some(problem) = judge_state(&resealed(&edited.to_string()), &needles) {
            bad.push(format!("{name}: {problem}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {total} cases failed:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
