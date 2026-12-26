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
        default: default.into(),
        unit: unit.map(str::to_string),
        mutable: true,
    }
}

fn catalogue() -> Vec<Module> {
    vec![Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![
            Parameter {
                name: "flag".to_string(),
                value_type: ValueType::Boolean,
                default: None,
                unit: None,
                per_agent: false,
            },
            Parameter {
                name: "count".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(10),
                },
                default: Some(Value::Integer(3)),
                unit: Some("sheep".to_string()),
                per_agent: false,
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
            .map(|(n, v)| (n.to_string(), v.into()))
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

// ---- Damage, headers, exact values, errors and weekly processes ----

fn sum_of(body: &str) -> String {
    format!("{:016x}", fnv1a(body.as_bytes()))
}

/// A small model whose save is a few hundred bytes, with a multi-byte character in it.
fn small_manifest() -> Manifest {
    let mut manifest = rich_manifest();
    manifest.entity_types[0].properties.truncate(2);
    manifest.entity_types[0].properties[1] = property(
        "label",
        ValueType::String,
        Value::String("\u{1F980}".to_string()),
        None,
    );
    manifest.initial = vec![EntityGroup {
        entity_type: "Thing".to_string(),
        count: 2,
        values: vec![(
            "label".to_string(),
            Value::String("q\"\u{e9}".to_string()).into(),
        )],
        stocks: vec![("gloop".to_string(), 3)],
    }];
    manifest.calendar.periods.clear();
    manifest
}

fn small_save() -> String {
    let mut model = Model::start(small_manifest(), &catalogue()).unwrap();
    model.step().unwrap();
    model.save().unwrap()
}

fn load_safely(text: &str) -> Result<Result<Model, LoadError>, ()> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Model::load(text, &catalogue())
    }))
    .map_err(|_| ())
}

#[test]
fn any_one_changed_byte_or_any_cut_is_refused_without_a_panic() {
    let text = small_save();
    assert!(
        text.len() < 3_000,
        "keep the damage run small: {}",
        text.len()
    );
    let mut failures = vec![];
    let mut tried = 0;
    let bytes = text.as_bytes();
    for i in 0..bytes.len() {
        let b = bytes[i];
        let mut others = vec![
            b ^ 0x20,
            b'0',
            b'1',
            b'9',
            b'\n',
            b' ',
            b'x',
            b'"',
            0,
            b.wrapping_add(1),
            b.wrapping_sub(1),
        ];
        others.sort_unstable();
        others.dedup();
        for m in others.into_iter().filter(|m| *m != b) {
            let mut damaged = bytes.to_vec();
            damaged[i] = m;
            let Ok(damaged) = String::from_utf8(damaged) else {
                continue;
            };
            tried += 1;
            match load_safely(&damaged) {
                Err(()) => failures.push(format!("byte {i} -> {m}: panicked")),
                Ok(Ok(_)) => failures.push(format!("byte {i} -> {m}: accepted")),
                Ok(Err(_)) => {}
            }
        }
    }
    for cut in (0..text.len()).filter(|i| text.is_char_boundary(*i)) {
        tried += 1;
        match load_safely(&text[..cut]) {
            Err(()) => failures.push(format!("cut at {cut}: panicked")),
            Ok(Ok(_)) => failures.push(format!("cut at {cut}: accepted")),
            Ok(Err(_)) => {}
        }
    }
    assert!(tried > 2_000, "{tried}");
    failures.truncate(30);
    assert!(
        failures.is_empty(),
        "of {tried} damaged texts:\n{}",
        failures.join("\n")
    );
}

#[test]
fn the_first_line_is_checked_before_the_version_before_the_checksum_before_the_json() {
    let text = small_save();
    let (header, body) = text.split_once('\n').unwrap();
    let right = sum_of(body);
    assert_eq!(header, format!("econlab-checkpoint 1 {right}"));
    let load = |text: &str| Model::load(text, &catalogue()).err();
    let not = Some(LoadError::NotACheckpoint);
    let version = |v: &str| Some(LoadError::UnsupportedVersion(v.to_string()));

    assert_eq!(load(""), not);
    assert_eq!(load(header), not, "no newline");
    for first in [
        format!("econlab-checkpointx 1 {right}"),
        format!("Econlab-checkpoint 1 {right}"),
        format!("other 1 {right}"),
        format!("econlab-checkpoint 1 {right} extra"),
        "econlab-checkpoint 1".to_string(),
        format!("econlab-checkpoint {right}"),
        format!(" econlab-checkpoint 1 {right}"),
        format!("econlab-checkpoint  1 {right}"),
    ] {
        assert_eq!(load(&format!("{first}\n{body}")), not, "{first:?}");
    }

    for v in ["2", "0", "01", "1.0", "-1", "x"] {
        assert_eq!(
            load(&format!("econlab-checkpoint {v} {right}\n{body}")),
            version(v)
        );
        // The version is checked before the checksum.
        let wrong = "0".repeat(16);
        assert_eq!(
            load(&format!("econlab-checkpoint {v} {wrong}\n{body}")),
            version(v)
        );
    }

    let mut flipped = right.clone();
    flipped.replace_range(0..1, if right.starts_with('0') { "1" } else { "0" });
    assert_eq!(
        load(&format!("econlab-checkpoint 1 {flipped}\n{body}")),
        Some(LoadError::Damaged)
    );
    assert_eq!(
        load(&format!("{header}\r\n{body}")),
        Some(LoadError::Damaged),
        "CRLF"
    );
    let hex = right.to_uppercase();
    if hex != right {
        assert_eq!(
            load(&format!("econlab-checkpoint 1 {hex}\n{body}")),
            Some(LoadError::Damaged),
            "uppercase"
        );
    }
    // The checksum is checked before the JSON; a right one on junk reaches the JSON.
    let junk = "this is not json";
    let wrong = "0".repeat(16);
    assert_eq!(
        load(&format!("econlab-checkpoint 1 {wrong}\n{junk}")),
        Some(LoadError::Damaged)
    );
    assert!(matches!(
        load(&resealed(junk)),
        Some(LoadError::Unreadable(_))
    ));
}

// ---- Exact values ----

const FLOATS: [f64; 12] = [
    -0.0,
    0.1 + 0.2,
    f64::MIN_POSITIVE,
    5e-324,
    f64::MAX,
    f64::MIN,
    1e23,
    2.225_073_858_507_201e-308,
    1.0 / 3.0,
    0.0,
    0.9719863718547629,
    0.011935154727148345,
];

const STRINGS: [&str; 8] = [
    "",
    "q\"uote",
    "back\\slash",
    "line\nbreak\r\nand\ttab",
    "nul\u{0}here",
    "\u{1F980} crab",
    "\u{2028}\u{2029}",
    "\u{e9}\u{4e2d} </script>",
];

fn exact(v: &Value) -> String {
    match v {
        Value::Float(f) => format!("Float({:016x})", f.to_bits()),
        other => format!("{other:?}"),
    }
}

fn values_catalogue() -> Vec<Module> {
    let float = |name: String| Parameter {
        name,
        value_type: ValueType::Float {
            min: None,
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    };
    let mut parameters: Vec<Parameter> =
        (0..FLOATS.len()).map(|i| float(format!("f{i}"))).collect();
    parameters.push(Parameter {
        name: "lowest".to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    });
    parameters.push(Parameter {
        name: "highest".to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    });
    parameters.push(Parameter {
        name: "text".to_string(),
        value_type: ValueType::String,
        default: None,
        unit: None,
        per_agent: false,
    });
    parameters.push(Parameter {
        name: "nothing".to_string(),
        value_type: ValueType::String,
        default: Some(Value::Null),
        unit: None,
        per_agent: false,
    });
    vec![Module {
        description: Default::default(),
        repeatable: false,
        parameters,
        ..module("values", |setup| {
            let ids: Vec<econlab_kernel::EntityId> = setup.world().entity_ids().collect();
            let target = *ids.last().unwrap();
            setup.add_process(common::process("life", "first", "day", 0, move |tick| {
                let day = tick.number();
                let mut tx = tick.begin("life", None, &[], &[])?;
                match day {
                    1 => {
                        tx.create_entity("Thing", &[])?;
                        tx.set_status(ids[3], Status::Ended)?;
                        tx.set_status(ids[4], Status::Ended)?;
                    }
                    2 => {
                        tx.set_status(ids[1], Status::Inactive)?;
                        tx.set_status(ids[4], Status::Archived)?;
                    }
                    _ => return Ok(()),
                }
                tx.commit()?;
                Ok(())
            }));
            setup.add_process(common::process("roll", "first", "day", 0, move |tick| {
                let mut random = tick.random("roll");
                let n = random.between(i64::MIN, i64::MAX)?;
                let f = random.fraction();
                let mut tx = tick.begin("roll", None, &[], &[])?;
                tx.set_property(target, "n", Value::Integer(n))?;
                tx.set_property(target, "f", Value::Float(f))?;
                tx.commit()?;
                Ok(())
            }));
            Ok(())
        })
    }]
}

fn values_manifest(seed: u64) -> Manifest {
    let mut manifest = bare_manifest();
    let mut parameters: Vec<(String, Value)> = FLOATS
        .iter()
        .enumerate()
        .map(|(i, f)| (format!("f{i}"), Value::Float(*f)))
        .collect();
    parameters.push(("lowest".to_string(), Value::Integer(i64::MIN)));
    parameters.push(("highest".to_string(), Value::Integer(i64::MAX)));
    parameters.push(("text".to_string(), Value::String(STRINGS[3].to_string())));
    manifest.modules = vec![ModuleUse {
        id: "values".to_string(),
        version: 1,
        parameters,
    }];
    manifest.entity_types = vec![EntityType {
        name: "Thing".to_string(),
        version: 1,
        properties: vec![
            property(
                "n",
                ValueType::Integer {
                    min: None,
                    max: None,
                },
                Value::Null,
                None,
            ),
            property(
                "f",
                ValueType::Float {
                    min: None,
                    max: None,
                },
                Value::Null,
                None,
            ),
            property("s", ValueType::String, Value::Null, None),
        ],
    }];
    let one = |name: &str, value: Value| EntityGroup {
        entity_type: "Thing".to_string(),
        count: 1,
        values: vec![(name.to_string(), value.into())],
        stocks: vec![],
    };
    let mut initial: Vec<EntityGroup> = FLOATS.iter().map(|f| one("f", Value::Float(*f))).collect();
    initial.push(one("n", Value::Integer(i64::MIN)));
    initial.push(one("n", Value::Integer(i64::MAX)));
    initial.push(one("n", Value::Null));
    initial.extend(
        STRINGS
            .iter()
            .map(|s| one("s", Value::String(s.to_string()))),
    );
    initial.push(one("n", Value::Integer(0)));
    manifest.initial = initial;
    manifest.seed = seed;
    manifest
}

fn exact_state(model: &Model) -> Vec<String> {
    let w = model.world();
    let mut out = vec![
        format!("tick {}", model.tick()),
        format!("{:?}", model.manifest().modules),
        format!("{}", model.manifest().seed),
    ];
    for e in w.entity_ids() {
        let props: Vec<String> = ["n", "f", "s"]
            .iter()
            .map(|p| exact(&w.property(e, p).unwrap()))
            .collect();
        out.push(format!("{e:?} {:?} {props:?}", w.status(e).unwrap()));
    }
    out
}

#[test]
fn values_seeds_and_every_status_survive_the_text_exactly_and_random_numbers_carry_on() {
    for seed in [0, (1_u64 << 53) + 1, u64::MAX] {
        let mut model = Model::start(values_manifest(seed), &values_catalogue()).unwrap();
        for day in 1..=3 {
            assert_eq!(model.step(), Ok(day));
        }
        let w = model.world();
        let ids: Vec<_> = w.entity_ids().collect();
        let statuses: Vec<Status> = ids.iter().map(|e| w.status(*e).unwrap()).collect();
        assert_eq!(statuses[0], Status::Active);
        assert_eq!(statuses[1], Status::Inactive);
        assert_eq!(statuses[3], Status::Ended);
        assert_eq!(statuses[4], Status::Archived);
        assert_eq!(statuses[ids.len() - 1], Status::Created);

        let text = model.save().unwrap();
        let mut loaded = Model::load(&text, &values_catalogue()).unwrap();
        assert_eq!(loaded.manifest().seed, seed);
        assert_eq!(exact_state(&loaded), exact_state(&model), "seed {seed}");
        assert_eq!(loaded.save().unwrap(), text);
        // The floats in the entities, by bits, equal the ones put in.
        for (i, f) in FLOATS.iter().enumerate() {
            let got = loaded.world().property(ids[i], "f").unwrap();
            assert_eq!(exact(&got), exact(&Value::Float(*f)), "float {i}");
        }
        for (i, s) in STRINGS.iter().enumerate() {
            let got = loaded.world().property(ids[FLOATS.len() + 3 + i], "s");
            assert_eq!(got, Ok(Value::String(s.to_string())));
        }
        assert_eq!(
            loaded.world().property(ids[FLOATS.len()], "n"),
            Ok(Value::Integer(i64::MIN))
        );
        assert_eq!(
            loaded.world().property(ids[FLOATS.len() + 1], "n"),
            Ok(Value::Integer(i64::MAX))
        );
        assert_eq!(
            loaded.world().property(ids[FLOATS.len() + 2], "n"),
            Ok(Value::Null)
        );

        for day in 4..=8 {
            assert_eq!(model.step(), Ok(day));
            assert_eq!(loaded.step(), Ok(day));
            assert_eq!(
                exact_state(&loaded),
                exact_state(&model),
                "seed {seed} day {day}"
            );
        }
    }
}

// ---- Manifest refusals, error chains, weekly processes ----

#[test]
fn a_bad_manifest_in_a_save_is_refused_as_start_would_and_before_any_bad_state() {
    let mut model = Model::start(small_manifest(), &catalogue()).unwrap();
    model.step().unwrap();
    let text = model.save().unwrap();
    let body: serde_json::Value = serde_json::from_str(text.split_once('\n').unwrap().1).unwrap();
    let wrong_engine = {
        let mut manifest = model.manifest().clone();
        manifest.engine = "9.9.9".to_string();
        manifest
    };
    let mut edited = body.clone();
    edited["manifest"]["engine"] = serde_json::json!("9.9.9");
    let engine_text = resealed(&edited.to_string());
    let expected = Model::start(wrong_engine, &catalogue()).err().unwrap();
    assert_eq!(
        Model::load(&engine_text, &catalogue()).err(),
        Some(LoadError::Manifest(expected.clone()))
    );

    // Not in the catalogue, and at another version.
    let expected = Model::start(model.manifest().clone(), &[]).err().unwrap();
    assert_eq!(
        Model::load(&text, &[]).err(),
        Some(LoadError::Manifest(expected))
    );
    let mut newer = catalogue();
    newer[0].version = 2;
    let expected = Model::start(model.manifest().clone(), &newer)
        .err()
        .unwrap();
    assert_eq!(
        Model::load(&text, &newer).err(),
        Some(LoadError::Manifest(expected))
    );

    // A bad manifest and a bad state together: the manifest is reported.
    edited["state"]["types"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"name": "Ghost", "properties": []}));
    assert!(matches!(
        Model::load(&resealed(&edited.to_string()), &catalogue()).err(),
        Some(LoadError::Manifest(_))
    ));
    // Unreadable JSON is reported before the manifest is looked at.
    edited["surprise"] = serde_json::json!(1);
    assert!(matches!(
        Model::load(&resealed(&edited.to_string()), &catalogue()).err(),
        Some(LoadError::Unreadable(_))
    ));
}

#[test]
fn load_errors_keep_their_cause_and_say_it() {
    use std::error::Error;
    let text = small_save();
    let body: serde_json::Value = serde_json::from_str(text.split_once('\n').unwrap().1).unwrap();

    let manifest_error = Model::load(&text, &[]).err().unwrap();
    let LoadError::Manifest(inner) = &manifest_error else {
        panic!("{manifest_error:?}");
    };
    assert_eq!(
        manifest_error.source().unwrap().to_string(),
        inner.to_string()
    );
    assert!(manifest_error.to_string().contains(&inner.to_string()));

    let mut bad = body.clone();
    bad["state"]["types"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"name": "Ghost", "properties": []}));
    let restore_error = Model::load(&resealed(&bad.to_string()), &catalogue())
        .err()
        .unwrap();
    let LoadError::Restore(inner) = &restore_error else {
        panic!("{restore_error:?}");
    };
    assert_eq!(
        restore_error.source().unwrap().to_string(),
        inner.to_string()
    );
    assert!(restore_error.to_string().contains(&inner.to_string()));
    assert!(restore_error.to_string().contains("Ghost"));

    let (header, rest) = text.split_once('\n').unwrap();
    let sum = header.rsplit(' ').next().unwrap();
    let others = [
        (
            LoadError::NotACheckpoint,
            Model::load("nope", &catalogue()).err().unwrap(),
            None,
        ),
        (
            LoadError::UnsupportedVersion("7".to_string()),
            Model::load(&format!("econlab-checkpoint 7 {sum}\n{rest}"), &catalogue())
                .err()
                .unwrap(),
            Some("7"),
        ),
        (
            LoadError::Damaged,
            Model::load(
                &format!("econlab-checkpoint 1 {}\n{rest}", "0".repeat(16)),
                &catalogue(),
            )
            .err()
            .unwrap(),
            None,
        ),
    ];
    for (expected, got, mention) in others {
        assert_eq!(got, expected);
        assert!(got.source().is_none(), "{got:?}");
        assert!(!got.to_string().is_empty());
        if let Some(word) = mention {
            assert!(got.to_string().contains(word));
        }
    }
    let mut unknown = body.clone();
    unknown["surprise"] = serde_json::json!(1);
    let unreadable = Model::load(&resealed(&unknown.to_string()), &catalogue())
        .err()
        .unwrap();
    let LoadError::Unreadable(reason) = &unreadable else {
        panic!("{unreadable:?}");
    };
    assert!(unreadable.source().is_none());
    assert!(unreadable.to_string().contains(reason.as_str()));
}

#[test]
fn a_weekly_process_with_an_offset_runs_on_the_same_days_after_loading() {
    let weekly = || Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![],
        ..module("weekly", |setup| {
            for (name, offset) in [("w0", 0), ("w3", 3), ("w6", 6)] {
                setup.add_process(common::process(
                    name,
                    "first",
                    "week",
                    offset,
                    move |tick| {
                        let first = tick.entity_ids().next().unwrap();
                        let mut tx = tick.begin(name, None, &[], &[])?;
                        tx.add(first, "gloop", 1)?;
                        tx.commit()?;
                        Ok(())
                    },
                ));
            }
            Ok(())
        })
    };
    let mut manifest = small_manifest();
    manifest.modules = vec![common::uses("weekly")];
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 7,
    }];
    let modules = vec![weekly()];
    let days_of = |model: &mut Model, from: u64, to: u64| {
        let mut seen: Vec<(String, u64)> = vec![];
        for day in from..=to {
            assert_eq!(model.step(), Ok(day));
            seen.extend(
                model
                    .take_events()
                    .into_iter()
                    .filter(|e| e.info.kind.starts_with('w'))
                    .map(|e| (e.info.kind, e.info.tick)),
            );
        }
        seen
    };
    let mut whole = Model::start(manifest.clone(), &modules).unwrap();
    whole.take_events();
    let all = days_of(&mut whole, 1, 40);
    assert!(all.iter().any(|(k, d)| k == "w3" && *d == 10));
    for saved_on in 5..=9 {
        let mut model = Model::start(manifest.clone(), &modules).unwrap();
        for day in 1..=saved_on {
            assert_eq!(model.step(), Ok(day));
        }
        let mut loaded = Model::load(&model.save().unwrap(), &modules).unwrap();
        let after = days_of(&mut loaded, saved_on + 1, 40);
        let expected: Vec<_> = all.iter().filter(|(_, d)| *d > saved_on).cloned().collect();
        assert_eq!(after, expected, "saved on day {saved_on}");
    }
}

#[test]
fn a_saved_tick_or_event_number_above_i64_max_is_refused_and_exactly_i64_max_does_not_panic() {
    let mut model = Model::start(values_manifest(5), &values_catalogue()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
    }
    let text = model.save().unwrap();
    let body: serde_json::Value = serde_json::from_str(text.split_once('\n').unwrap().1).unwrap();
    let too_big = [i64::MAX as u64 + 1, u64::MAX - 1, u64::MAX];
    let mut bad = vec![];
    for field in ["tick", "next_event"] {
        for n in too_big {
            let mut edited = body.clone();
            edited["state"][field] = serde_json::json!(n);
            let text = resealed(&edited.to_string());
            let loaded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Model::load(&text, &values_catalogue()).map(|mut m| {
                    let _ = m.step();
                })
            }));
            match loaded {
                Err(_) => bad.push(format!("{field} {n}: panicked")),
                Ok(Ok(())) => bad.push(format!("{field} {n}: accepted")),
                Ok(Err(LoadError::Restore(e))) if e.to_string().contains(&n.to_string()) => {}
                Ok(Err(other)) => bad.push(format!("{field} {n}: {other:?}")),
            }
        }
        // Exactly i64::MAX loads and steps without a panic.
        let mut edited = body.clone();
        edited["state"][field] = serde_json::json!(i64::MAX);
        let text = resealed(&edited.to_string());
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut loaded = Model::load(&text, &values_catalogue()).unwrap();
            let _ = loaded.step();
            let _ = loaded.step();
        }));
        if ran.is_err() {
            bad.push(format!("{field} i64::MAX: panicked"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_save_leaves_out_a_null_parameter_and_load_fills_it_in_again() {
    let catalogue = vec![Module {
        parameters: vec![
            Parameter {
                name: "at".to_string(),
                value_type: ValueType::String,
                default: Some(Value::Null),
                unit: None,
                per_agent: false,
            },
            Parameter {
                name: "count".to_string(),
                value_type: ValueType::Integer {
                    min: None,
                    max: None,
                },
                default: Some(Value::Integer(3)),
                unit: None,
                per_agent: false,
            },
        ],
        ..module("nully", |_| Ok(()))
    }];
    let manifest = Manifest {
        modules: vec![ModuleUse {
            id: "nully".to_string(),
            version: 1,
            parameters: vec![],
        }],
        ..bare_manifest()
    };
    let saved = Model::start(manifest, &catalogue).unwrap().save().unwrap();
    let body: serde_json::Value = serde_json::from_str(saved.split_once('\n').unwrap().1).unwrap();
    let written = body["manifest"]["modules"][0]["parameters"].to_string();
    assert!(
        !written.contains("\"at\""),
        "null parameter was saved: {written}"
    );
    assert!(
        written.contains("\"count\""),
        "non-null parameter missing: {written}"
    );

    let loaded = Model::load(&saved, &catalogue).unwrap();
    let parameters = &loaded.manifest().modules[0].parameters;
    assert!(
        parameters.contains(&("at".to_string(), Value::Null)),
        "{parameters:?}"
    );
    assert_eq!(loaded.save().unwrap(), saved);
}
