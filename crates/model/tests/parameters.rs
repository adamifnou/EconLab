use std::sync::atomic::{AtomicUsize, Ordering};

use econlab_kernel::{EntityId, EntityType, TransactionInfo, Value, ValueError, ValueType, World};
use econlab_model::{Manifest, ManifestError, Model, Module, ModuleUse, Parameter, Setup};

mod common;
use common::{Installed, bare_manifest, module};

fn param(name: &str, value_type: ValueType, default: Option<Value>) -> Parameter {
    Parameter {
        name: name.to_string(),
        value_type,
        default,
        unit: None,
        per_agent: false,
    }
}

fn between(min: i64, max: i64) -> ValueType {
    ValueType::Integer {
        min: Some(min),
        max: Some(max),
    }
}

fn kinds() -> ValueType {
    ValueType::Enumeration {
        allowed: vec!["wind".to_string(), "water".to_string()],
    }
}

fn given(parameters: &[(&str, Value)]) -> Vec<(String, Value)> {
    parameters
        .iter()
        .map(|(name, value)| (name.to_string(), value.clone()))
        .collect()
}

fn manifest_using(id: &str, parameters: &[(&str, Value)]) -> Manifest {
    Manifest {
        modules: vec![ModuleUse {
            id: id.to_string(),
            version: 1,
            parameters: given(parameters),
        }],
        ..bare_manifest()
    }
}

// Declared in this order: flag, count, label, kind, ratio, motto.
fn declared() -> Vec<Parameter> {
    let mut count = param("count", between(0, 10), Some(Value::Integer(3)));
    count.unit = Some("sheep".to_string());
    vec![
        param("flag", ValueType::Boolean, None),
        count,
        param("label", ValueType::String, Some(Value::Null)),
        param("kind", kinds(), Some(Value::Null)),
        param(
            "ratio",
            ValueType::Float {
                min: Some(0.0),
                max: Some(1.0),
            },
            Some(Value::Float(0.25)),
        ),
        param("motto", ValueType::String, None),
    ]
}

fn report(setup: &mut Setup<'_>) -> Installed {
    let seen = ["flag", "count", "label", "kind", "ratio", "motto", "nope"]
        .map(|name| setup.parameter(name));
    Err(format!("{seen:?}").into())
}

fn nothing(_: &mut Setup<'_>) -> Installed {
    Ok(())
}

fn with_parameters(id: &str, install: fn(&mut Setup<'_>) -> Installed) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        parameters: declared(),
        ..module(id, install)
    }
}

/// Given in a different order from the one the module declares.
fn some_given() -> Vec<(&'static str, Value)> {
    vec![
        ("kind", Value::Enumeration("water".to_string())),
        ("ratio", Value::Float(0.75)),
        ("flag", Value::Boolean(true)),
        ("motto", Value::String("moo".to_string())),
    ]
}

#[test]
fn parameters_given_defaulted_and_null_reach_install_and_the_manifest_comes_back_filled_in() {
    let catalogue = [
        with_parameters("seen", report),
        with_parameters("quiet", nothing),
    ];

    let error = Model::start(manifest_using("seen", &some_given()), &catalogue)
        .err()
        .unwrap();
    assert_eq!(
        error,
        ManifestError::Install {
            module: "seen".to_string(),
            reason: "[Some(Boolean(true)), Some(Integer(3)), Some(Null), \
                     Some(Enumeration(\"water\")), Some(Float(0.75)), Some(String(\"moo\")), None]"
                .to_string(),
        }
    );

    let manifest = manifest_using("quiet", &some_given());
    let model = Model::start(manifest.clone(), &catalogue).unwrap();
    let filled = Manifest {
        modules: vec![ModuleUse {
            id: "quiet".to_string(),
            version: 1,
            parameters: given(&[
                ("flag", Value::Boolean(true)),
                ("count", Value::Integer(3)),
                ("label", Value::Null),
                ("kind", Value::Enumeration("water".to_string())),
                ("ratio", Value::Float(0.75)),
                ("motto", Value::String("moo".to_string())),
            ]),
        }],
        ..manifest
    };
    assert_eq!(model.manifest(), &filled);

    let again = Model::start(model.manifest().clone(), &catalogue).unwrap();
    assert_eq!(again.manifest(), &filled);
}

static INSTALLED: AtomicUsize = AtomicUsize::new(0);

fn count_install(_: &mut Setup<'_>) -> Installed {
    INSTALLED.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

fn dairy() -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![
            param("units", between(0, 10), None),
            param("share", between(0, 10), Some(Value::Integer(5))),
            param(
                "breed",
                kinds(),
                Some(Value::Enumeration("wind".to_string())),
            ),
            param("organic", ValueType::Boolean, Some(Value::Boolean(true))),
            param("owner", ValueType::Reference, Some(Value::Null)),
        ],
        ..module("dairy", count_install)
    }
}

fn faulty() -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![param("cap", between(0, 10), Some(Value::Integer(50)))],
        ..module("faulty", count_install)
    }
}

/// An id that the kernel issued, since a model has no way to make one up.
fn some_entity() -> EntityId {
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "T".to_string(),
            version: 1,
            properties: vec![],
        })
        .unwrap();
    let mut tx = world
        .begin(TransactionInfo {
            kind: "make".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    let id = tx.create_entity("T", &[]).unwrap();
    tx.commit().unwrap();
    id
}

#[test]
fn bad_parameters_are_refused_with_messages_naming_module_and_parameter() {
    let catalogue = [dairy(), faulty()];
    let start = |manifest: Manifest| Model::start(manifest, &catalogue).err();
    let units = |value: Value| vec![("units", value)];
    let invalid = |module: &str, parameter: &str, reason: ValueError| {
        Some(ManifestError::InvalidParameter {
            module: module.to_string(),
            parameter: parameter.to_string(),
            reason,
        })
    };

    let owner = some_entity();
    let cases: Vec<(Manifest, Option<ManifestError>)> = vec![
        (
            manifest_using(
                "dairy",
                &[("units", Value::Integer(1)), ("owner", Value::Null)],
            ),
            None,
        ),
        (
            manifest_using(
                "dairy",
                &[("units", Value::Integer(1)), ("zzz", Value::Null)],
            ),
            Some(ManifestError::UnknownParameter {
                module: "dairy".to_string(),
                parameter: "zzz".to_string(),
            }),
        ),
        (
            manifest_using(
                "dairy",
                &[("units", Value::Integer(1)), ("units", Value::Integer(2))],
            ),
            Some(ManifestError::DuplicateParameter {
                module: "dairy".to_string(),
                parameter: "units".to_string(),
            }),
        ),
        (
            manifest_using("dairy", &[]),
            Some(ManifestError::MissingParameter {
                module: "dairy".to_string(),
                parameter: "units".to_string(),
            }),
        ),
        (
            manifest_using("dairy", &units(Value::Boolean(true))),
            invalid("dairy", "units", ValueError::WrongType),
        ),
        (
            manifest_using("dairy", &units(Value::Integer(11))),
            invalid("dairy", "units", ValueError::OutOfRange),
        ),
        (
            manifest_using(
                "dairy",
                &[
                    ("units", Value::Integer(1)),
                    ("breed", Value::Enumeration("coal".to_string())),
                ],
            ),
            invalid("dairy", "breed", ValueError::NotAllowed),
        ),
        (
            manifest_using("dairy", &units(Value::Null)),
            invalid("dairy", "units", ValueError::NullNotAllowed),
        ),
        (
            manifest_using(
                "dairy",
                &[("units", Value::Integer(1)), ("share", Value::Null)],
            ),
            invalid("dairy", "share", ValueError::NullNotAllowed),
        ),
        (
            manifest_using(
                "dairy",
                &[
                    ("units", Value::Integer(1)),
                    ("owner", Value::Reference(owner)),
                ],
            ),
            invalid("dairy", "owner", ValueError::ReferenceDefault),
        ),
        (
            manifest_using("faulty", &[]),
            invalid("faulty", "cap", ValueError::OutOfRange),
        ),
        // The first module's error comes before the second module's being unknown.
        (
            Manifest {
                modules: vec![
                    ModuleUse {
                        id: "dairy".to_string(),
                        version: 1,
                        parameters: vec![],
                    },
                    ModuleUse {
                        id: "ghost".to_string(),
                        version: 1,
                        parameters: vec![],
                    },
                ],
                ..bare_manifest()
            },
            Some(ManifestError::MissingParameter {
                module: "dairy".to_string(),
                parameter: "units".to_string(),
            }),
        ),
    ];

    let mut refusals: Vec<(ManifestError, String)> = vec![];
    for (index, (manifest, expected)) in cases.into_iter().enumerate() {
        let error = start(manifest);
        assert_eq!(error, expected, "case {index}");
        if let Some(error) = error {
            if !refusals.iter().any(|(seen, _)| *seen == error) {
                refusals.push((error.clone(), error.to_string()));
            }
            let (module, parameter) = match &error {
                ManifestError::UnknownParameter { module, parameter }
                | ManifestError::DuplicateParameter { module, parameter }
                | ManifestError::MissingParameter { module, parameter }
                | ManifestError::InvalidParameter {
                    module, parameter, ..
                } => (module, parameter),
                other => panic!("case {index}: unexpected {other:?}"),
            };
            let message = error.to_string();
            assert!(message.contains(module.as_str()), "{message}");
            assert!(message.contains(parameter.as_str()), "{message}");
        }
    }
    // Only the one good case started.
    assert_eq!(INSTALLED.load(Ordering::SeqCst), 1);

    // Different errors give different messages.
    for (i, (_, a)) in refusals.iter().enumerate() {
        for (_, b) in &refusals[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

static SEEN_RESERVE: std::sync::Mutex<Vec<Option<Value>>> = std::sync::Mutex::new(Vec::new());

fn remember_reserve(setup: &mut Setup<'_>) -> Installed {
    SEEN_RESERVE
        .lock()
        .unwrap()
        .push(setup.parameter("reserve").cloned());
    Ok(())
}

fn with_reserve(per_agent: bool) -> Module {
    let mut reserve = param("reserve", between(0, 10), None);
    reserve.per_agent = per_agent;
    Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![reserve],
        ..module("saver", remember_reserve)
    }
}

#[test]
fn a_per_agent_whole_parameter_takes_a_number_or_a_property_name_and_others_refuse_a_name() {
    let start = |per_agent: bool, value: Value| {
        Model::start(
            manifest_using("saver", &[("reserve", value)]),
            &[with_reserve(per_agent)],
        )
        .err()
    };

    assert!(start(true, Value::Integer(3)).is_none());
    assert!(start(true, Value::String("reserve".to_string())).is_none());
    assert_eq!(
        *SEEN_RESERVE.lock().unwrap(),
        [
            Some(Value::Integer(3)),
            Some(Value::String("reserve".to_string()))
        ]
    );

    assert_eq!(
        start(false, Value::String("reserve".to_string())),
        Some(ManifestError::InvalidParameter {
            module: "saver".to_string(),
            parameter: "reserve".to_string(),
            reason: ValueError::WrongType,
        })
    );
}
