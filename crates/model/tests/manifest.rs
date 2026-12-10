use econlab_kernel::{
    Calendar, Change, EntityError, EntityId, EntityType, Period, Property, RegistrationError,
    Resource, ResourceError, ResourceNature, Status, TransactionError, TransactionInfo, Value,
    ValueType, engine_version,
};
use econlab_model::{Category, EntityGroup, Manifest, ManifestError, Model};

const ALL_CATEGORIES: [Category; 9] = [
    Category::Behavior,
    Category::Information,
    Category::Demographics,
    Category::Production,
    Category::Allocation,
    Category::Finance,
    Category::Ownership,
    Category::Institutions,
    Category::ExternalSector,
];

/// A manifest with no modules, every category absent and nothing else in it.
fn bare_manifest() -> Manifest {
    Manifest {
        name: "bare".to_string(),
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![],
        absent: ALL_CATEGORIES.to_vec(),
        entity_types: vec![],
        resources: vec![],
        initial: vec![],
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![Period {
                name: "week".to_string(),
                ticks: 7,
            }],
        },
        phases: ["first", "second"].map(String::from).to_vec(),
        seed: 42,
    }
}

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
                default: Value::Integer(5),
                unit: None,
                mutable: true,
            },
            Property {
                name: "label".to_string(),
                value_type: ValueType::String,
                optional: true,
                default: Value::Null,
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
                default: Value::Integer(1),
                unit: None,
                mutable: true,
            },
            Property {
                name: "kind".to_string(),
                value_type: ValueType::Enumeration {
                    allowed: vec!["wind".to_string(), "water".to_string()],
                },
                optional: false,
                default: Value::Enumeration("wind".to_string()),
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
            .map(|(name, value)| (name.to_string(), value.clone()))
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
