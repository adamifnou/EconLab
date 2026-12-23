use econlab_kernel::{
    Change, EntityError, EntityId, EntityType, Property, RegistrationError, Resource,
    ResourceError, ResourceNature, Status, TransactionError, TransactionInfo, Value, ValueType,
    engine_version,
};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model, standard_phases};

mod common;
use common::bare_manifest;

#[test]
fn a_manifest_with_no_modules_and_every_category_absent_starts_and_steps() {
    let manifest = bare_manifest();
    let mut model = Model::start(manifest.clone(), &[]).unwrap();

    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    assert_eq!(model.seed(), 42);
    assert!(model.world().events().is_empty());
    assert_eq!(model.manifest(), &manifest);
}

#[test]
fn the_model_name_and_engine_version_are_checked_first() {
    let running = engine_version();
    let start = |name: &str, engine: &str| {
        let manifest = Manifest {
            name: name.to_string(),
            engine: engine.to_string(),
            ..bare_manifest()
        };
        Model::start(manifest, &[]).err()
    };

    let empty = start("", running).unwrap();
    assert_eq!(empty, ManifestError::EmptyName);

    let wrong = start("bare", "999.0.0").unwrap();
    assert_eq!(
        wrong,
        ManifestError::WrongEngine {
            wanted: "999.0.0".to_string(),
            running: running.to_string(),
        }
    );

    assert_eq!(start("", "999.0.0"), Some(ManifestError::EmptyName));
    assert_eq!(start("bare", running), None);

    let empty_message = empty.to_string();
    let wrong_message = wrong.to_string();
    assert!(!empty_message.is_empty());
    assert_ne!(empty_message, wrong_message);
    assert!(wrong_message.contains("999.0.0"), "{wrong_message}");
    assert!(wrong_message.contains(running), "{wrong_message}");
    let _: &dyn std::error::Error = &wrong;
}

fn farm_type() -> EntityType {
    EntityType {
        name: "Farm".to_string(),
        version: 1,
        properties: vec![
            Property {
                name: "acres".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(100),
                },
                optional: false,
                default: Value::Integer(5).into(),
                unit: None,
                mutable: true,
            },
            Property {
                name: "label".to_string(),
                value_type: ValueType::String,
                optional: true,
                default: Value::Null.into(),
                unit: None,
                mutable: true,
            },
        ],
    }
}

fn mill_type() -> EntityType {
    EntityType {
        name: "Mill".to_string(),
        version: 2,
        properties: vec![
            Property {
                name: "power".to_string(),
                value_type: ValueType::Integer {
                    min: None,
                    max: None,
                },
                optional: false,
                default: Value::Integer(1).into(),
                unit: None,
                mutable: true,
            },
            Property {
                name: "kind".to_string(),
                value_type: ValueType::Enumeration {
                    allowed: vec!["wind".to_string(), "water".to_string()],
                },
                optional: false,
                default: Value::Enumeration("wind".to_string()).into(),
                unit: None,
                mutable: false,
            },
        ],
    }
}

fn storable(name: &str) -> Resource {
    Resource {
        name: name.to_string(),
        unit: "kg".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

fn group(
    entity_type: &str,
    count: u32,
    values: &[(&str, Value)],
    stocks: &[(&str, i64)],
) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values: values
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone().into()))
            .collect(),
        stocks: stocks
            .iter()
            .map(|(name, amount)| (name.to_string(), *amount))
            .collect(),
    }
}

/// Two types and two storable resources, with the given groups.
fn manifest_with(initial: Vec<EntityGroup>) -> Manifest {
    Manifest {
        entity_types: vec![farm_type(), mill_type()],
        resources: vec![storable("grain"), storable("flour")],
        initial,
        ..bare_manifest()
    }
}

#[test]
fn initial_groups_become_active_entities_with_values_and_stock_in_one_setup_event() {
    let manifest = manifest_with(vec![
        group(
            "Farm",
            3,
            &[("acres", Value::Integer(40))],
            &[("grain", 10)],
        ),
        group(
            "Mill",
            2,
            &[("kind", Value::Enumeration("water".to_string()))],
            &[("grain", 4), ("flour", 6)],
        ),
        group("Farm", 0, &[("acres", Value::Integer(99))], &[("grain", 1)]),
    ]);
    let model = Model::start(manifest, &[]).unwrap();
    let world = model.world();

    assert_eq!(world.entity_type("Farm"), Some(&farm_type()));
    assert_eq!(world.entity_type("Mill"), Some(&mill_type()));
    assert_eq!(world.resource("grain"), Some(&storable("grain")));
    assert_eq!(world.resource("flour"), Some(&storable("flour")));

    let ids: Vec<EntityId> = world.entity_ids().collect();
    assert_eq!(ids.len(), 5);
    for (index, id) in ids.iter().enumerate() {
        let (type_name, first, second, grain, flour) = if index < 3 {
            ("Farm", Value::Integer(40), Value::Null, 10, 0)
        } else {
            (
                "Mill",
                Value::Integer(1),
                Value::Enumeration("water".to_string()),
                4,
                6,
            )
        };
        let (first_name, second_name) = if index < 3 {
            ("acres", "label")
        } else {
            ("power", "kind")
        };
        assert_eq!(world.type_name(*id), Ok(type_name), "entity {index}");
        assert_eq!(world.created_at(*id), Ok(0), "entity {index}");
        assert_eq!(world.status(*id), Ok(Status::Active), "entity {index}");
        assert_eq!(world.property(*id, first_name), Ok(first), "entity {index}");
        assert_eq!(
            world.property(*id, second_name),
            Ok(second),
            "entity {index}"
        );
        assert_eq!(world.stock(*id, "grain"), Ok(grain), "entity {index}");
        assert_eq!(world.stock(*id, "flour"), Ok(flour), "entity {index}");
    }

    assert_eq!(world.events().len(), 1);
    let event = &world.events()[0];
    assert_eq!(
        event.info,
        TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        }
    );
    let created = event
        .changes
        .iter()
        .filter(|change| matches!(change, Change::Created { .. }))
        .count();
    assert_eq!(created, 5);
}

#[test]
fn no_entities_means_no_setup_event() {
    let model = Model::start(manifest_with(vec![group("Farm", 0, &[], &[])]), &[]).unwrap();
    assert_eq!(model.world().entity_ids().count(), 0);
    assert!(model.world().events().is_empty());
}

#[test]
fn an_empty_initial_group_is_checked_like_the_same_group_with_one_entity() {
    let bad_groups = |count: u32| {
        [
            group("Ghost", count, &[], &[]),
            group("Farm", count, &[("nope", Value::Integer(1))], &[]),
            group("Farm", count, &[("acres", Value::Integer(101))], &[]),
            group("Farm", count, &[], &[("gold", 1)]),
        ]
    };
    let populated = || group("Mill", 2, &[], &[]);

    for (index, one) in bad_groups(1).into_iter().enumerate() {
        let expected = Model::start(manifest_with(vec![one]), &[]).err().unwrap();
        let empty = bad_groups(0).into_iter().nth(index).unwrap();

        let alone = Model::start(manifest_with(vec![empty.clone()]), &[]).err();
        assert_eq!(alone, Some(expected.clone()), "bad group {index} alone");

        let beside = Model::start(manifest_with(vec![populated(), empty]), &[]).err();
        assert_eq!(beside, Some(expected), "bad group {index} beside");
    }

    let ghost = Model::start(manifest_with(vec![group("Ghost", 0, &[], &[])]), &[]).err();
    assert_eq!(
        ghost,
        Some(ManifestError::Initial(TransactionError::Refused(
            EntityError::UnknownType("Ghost".to_string())
        )))
    );

    let valid = || group("Farm", 0, &[("acres", Value::Integer(40))], &[("grain", 3)]);
    let model = Model::start(manifest_with(vec![valid()]), &[]).unwrap();
    assert_eq!(model.world().entity_ids().count(), 0);
    assert!(model.world().events().is_empty());

    let model = Model::start(manifest_with(vec![populated(), valid()]), &[]).unwrap();
    assert_eq!(model.world().entity_ids().count(), 2);
    assert_eq!(model.world().events().len(), 1);
    let only_populated = Model::start(manifest_with(vec![populated()]), &[]).unwrap();
    assert_eq!(
        model.world().events()[0].changes,
        only_populated.world().events()[0].changes
    );
}

#[test]
fn bad_registrations_and_bad_initial_groups_are_refused_with_messages_that_name_them() {
    let start = |manifest: Manifest| Model::start(manifest, &[]).err().unwrap();

    let two_types = start(Manifest {
        entity_types: vec![farm_type(), farm_type()],
        ..bare_manifest()
    });
    assert_eq!(
        two_types,
        ManifestError::Registration(RegistrationError::DuplicateTypeName("Farm".to_string()))
    );
    assert!(two_types.to_string().contains("Farm"), "{two_types}");

    let two_resources = start(Manifest {
        resources: vec![storable("grain"), storable("grain")],
        ..bare_manifest()
    });
    assert_eq!(
        two_resources,
        ManifestError::Registration(RegistrationError::DuplicateResourceName(
            "grain".to_string()
        ))
    );
    assert!(
        two_resources.to_string().contains("grain"),
        "{two_resources}"
    );

    let both = start(Manifest {
        entity_types: vec![farm_type(), farm_type()],
        resources: vec![storable("grain"), storable("grain")],
        ..bare_manifest()
    });
    assert_eq!(two_types, both);

    let ghost_type = start(manifest_with(vec![group("Ghost", 1, &[], &[])]));
    assert_eq!(
        ghost_type,
        ManifestError::Initial(TransactionError::Refused(EntityError::UnknownType(
            "Ghost".to_string()
        )))
    );
    assert!(ghost_type.to_string().contains("Ghost"), "{ghost_type}");

    let gold = start(manifest_with(vec![group("Farm", 1, &[], &[("gold", 1)])]));
    assert_eq!(
        gold,
        ManifestError::Initial(TransactionError::ResourceRefused(
            ResourceError::UnknownResource("gold".to_string())
        ))
    );
    assert!(gold.to_string().contains("gold"), "{gold}");

    let messages = [&two_types, &two_resources, &ghost_type, &gold].map(|e| e.to_string());
    for (i, a) in messages.iter().enumerate() {
        for b in &messages[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn the_standard_phases_are_steps_two_to_nine_and_a_manifest_can_use_them() {
    let phases = standard_phases();
    assert_eq!(
        phases,
        [
            "demographics",
            "policy",
            "information",
            "planning",
            "production",
            "allocation",
            "settlement",
            "insolvency",
        ]
    );

    let manifest = Manifest {
        phases,
        ..bare_manifest()
    };
    let mut model = Model::start(manifest.clone(), &[]).unwrap();
    assert_eq!(model.manifest(), &manifest);
    assert_eq!(model.step(), Ok(1));
}

fn household_and_person_types() -> Vec<EntityType> {
    let named = |name: &str, properties| EntityType {
        name: name.to_string(),
        version: 1,
        properties,
    };
    let home = Property {
        name: "home".to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    vec![named("household", vec![]), named("person", vec![home])]
}

#[test]
fn a_spread_gives_member_i_the_household_first_plus_i_mod_over() {
    for people in [1000_usize, 2000] {
        let spread = econlab_model::Spread {
            entity_type: "household".to_string(),
            first: 0,
            over: 1000,
        };
        let group = |entity_type: &str, count, values| EntityGroup {
            entity_type: entity_type.to_string(),
            count,
            values,
            stocks: vec![],
        };
        let manifest = Manifest {
            entity_types: household_and_person_types(),
            initial: vec![
                group("household", 1000, vec![]),
                group(
                    "person",
                    people as u32,
                    vec![(
                        "home".to_string(),
                        econlab_model::GroupValue::Spread(spread),
                    )],
                ),
            ],
            ..bare_manifest()
        };

        let model = Model::start(manifest, &[]).unwrap();

        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        assert_eq!(ids.len(), 1000 + people);
        for i in 0..people {
            assert_eq!(
                model.world().property(ids[1000 + i], "home"),
                Ok(Value::Reference(ids[i % 1000])),
                "{people} people, person {i}"
            );
        }
    }
}

#[test]
fn a_spread_with_an_extra_field_or_an_extra_key_beside_it_is_not_read() {
    let spread = r#""Spread": {"entity_type": "household", "first": 0, "over": 1000"#;
    let wrap = |inner: &str| format!("\"values\": [[\"home\", {inner}]]");
    let plain = wrap(&format!("{{{spread}}}}}"));
    let inside = wrap(&format!("{{{spread}, \"x\": 1}}}}}}"));
    let beside = wrap(&format!("{{{spread}}}, \"x\": 1}}"));
    let text = {
        let mut m = bare_manifest();
        m.initial = vec![EntityGroup {
            entity_type: "person".to_string(),
            count: 1,
            values: vec![],
            stocks: vec![],
        }];
        m.to_text().replace("\"values\": []", &plain)
    };

    assert!(Manifest::from_text(&text).is_ok());
    assert!(Manifest::from_text(&text.replace(&plain, &inside)).is_err());
    assert!(Manifest::from_text(&text.replace(&plain, &beside)).is_err());
}

#[test]
fn a_bad_spread_is_refused_naming_the_group_even_when_the_group_is_empty() {
    let group = |entity_type: &str, count, spread: Option<(&str, u64, u64)>| EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values: spread
            .map(|(target, first, over)| {
                let spread = econlab_model::Spread {
                    entity_type: target.to_string(),
                    first,
                    over,
                };
                (
                    "home".to_string(),
                    econlab_model::GroupValue::Spread(spread),
                )
            })
            .into_iter()
            .collect(),
        stocks: vec![],
    };
    // (what, people, range) with 1000 households as group 1 and the people as group 2.
    let cases = [
        ("past the end", 1, ("household", 0, 1001)),
        ("starts past the end", 1, ("household", 1000, 1)),
        ("its own group", 1, ("person", 1000, 1)),
        ("a person in range", 1, ("household", 999, 2)),
        ("other type named", 1, ("farm", 0, 1000)),
        ("no entities", 1, ("household", 0, 0)),
        ("empty group", 0, ("household", 0, 1001)),
        ("empty group, no entities", 0, ("household", 0, 0)),
    ];
    for (what, count, range) in cases {
        let manifest = Manifest {
            entity_types: household_and_person_types(),
            initial: vec![
                group("household", 1000, None),
                group("person", count, Some(range)),
                group("household", 1, None),
            ],
            ..bare_manifest()
        };

        let error = Model::start(manifest, &[]).err().unwrap_or_else(|| {
            panic!("{what}: started");
        });

        assert!(
            !matches!(error, ManifestError::Initial(_)),
            "{what}: {error:?}"
        );
        let text = error.to_string();
        assert!(text.contains("starting group 2 (person)"), "{what}: {text}");
    }
}

#[test]
fn a_spread_ranging_across_an_empty_group_of_another_type_is_allowed() {
    let group = |entity_type: &str, count, values| EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values,
        stocks: vec![],
    };
    let spread = econlab_model::Spread {
        entity_type: "household".to_string(),
        first: 3,
        over: 5,
    };
    let mut entity_types = household_and_person_types();
    entity_types.push(EntityType {
        name: "bakery".to_string(),
        version: 1,
        properties: vec![],
    });
    let manifest = Manifest {
        entity_types,
        initial: vec![
            group("household", 5, vec![]),
            group("bakery", 0, vec![]),
            group("household", 5, vec![]),
            group(
                "person",
                10,
                vec![(
                    "home".to_string(),
                    econlab_model::GroupValue::Spread(spread),
                )],
            ),
        ],
        ..bare_manifest()
    };

    let model = Model::start(manifest, &[]).unwrap();

    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    assert_eq!(ids.len(), 20);
    for i in 0..10 {
        assert_eq!(
            model.world().property(ids[10 + i], "home"),
            Ok(Value::Reference(ids[3 + i % 5])),
            "person {i}"
        );
    }
}

#[test]
fn a_spread_on_a_missing_or_non_reference_property_is_refused_naming_the_group() {
    let mut entity_types = household_and_person_types();
    entity_types[1].properties.push(Property {
        name: "age".to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    });
    for (what, count, property) in [
        ("misspelt", 1, "hoem"),
        ("misspelt, empty group", 0, "hoem"),
        ("not a reference", 1, "age"),
        ("not a reference, empty group", 0, "age"),
    ] {
        let spread = econlab_model::Spread {
            entity_type: "household".to_string(),
            first: 0,
            over: 1,
        };
        let group = |entity_type: &str, count, values| EntityGroup {
            entity_type: entity_type.to_string(),
            count,
            values,
            stocks: vec![],
        };
        let manifest = Manifest {
            entity_types: entity_types.clone(),
            initial: vec![
                group("household", 1, vec![]),
                group(
                    "person",
                    count,
                    vec![(
                        property.to_string(),
                        econlab_model::GroupValue::Spread(spread),
                    )],
                ),
            ],
            ..bare_manifest()
        };

        let error = Model::start(manifest, &[])
            .err()
            .unwrap_or_else(|| panic!("{what}: started"));

        assert!(
            !matches!(error, ManifestError::Initial(_)),
            "{what}: {error:?}"
        );
        let text = error.to_string();
        assert!(text.contains("starting group 2 (person)"), "{what}: {text}");
    }
}

#[test]
fn a_phase_name_with_a_slash_or_an_empty_phase_name_is_refused_naming_it() {
    let start = |phase: &str| {
        let manifest = Manifest {
            phases: vec!["first".to_string(), phase.to_string()],
            ..bare_manifest()
        };
        Model::start(manifest, &[]).err()
    };

    let slashed = start("a/b").expect("a phase named a/b must be refused");
    assert!(slashed.to_string().contains("a/b"), "{slashed}");

    assert!(start("").is_some(), "an empty phase name must be refused");
}
