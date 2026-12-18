use econlab_kernel::{
    EntityError, EntityId, EntityType, Property, RegistrationError, Status, Transaction,
    TransactionError, TransactionInfo, Value, ValueError, ValueType, World,
};

/// Runs one operation in its own transaction at `tick`. A success commits. A refusal must also
/// refuse the commit with that same error and leave the entity ids and events as they were.
fn in_transaction<T>(
    world: &mut World,
    tick: u64,
    operation: impl FnOnce(&mut Transaction<'_>) -> Result<T, EntityError>,
) -> Result<T, EntityError> {
    let ids_before: Vec<EntityId> = world.entity_ids().collect();
    let events_before = world.events().to_vec();
    let info = TransactionInfo {
        kind: "test".to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    let result = operation(&mut tx);
    let committed = tx.commit();
    match &result {
        Ok(_) => {
            committed.unwrap();
        }
        Err(error) => {
            assert_eq!(committed, Err(TransactionError::Refused(error.clone())));
            assert_eq!(world.entity_ids().collect::<Vec<_>>(), ids_before);
            assert_eq!(world.events(), events_before.as_slice());
        }
    }
    result
}

/// Ticks may not go backwards, so changes happen at the tick of the last commit.
fn last_tick(world: &World) -> u64 {
    world.events().last().map_or(0, |event| event.info.tick)
}

fn create(
    world: &mut World,
    type_name: &str,
    tick: u64,
    values: &[(&str, Value)],
) -> Result<EntityId, EntityError> {
    in_transaction(world, tick, |tx| tx.create_entity(type_name, values))
}

fn change(world: &mut World, id: EntityId, name: &str, value: Value) -> Result<(), EntityError> {
    let tick = last_tick(world);
    in_transaction(world, tick, |tx| tx.set_property(id, name, value))
}

fn transition(world: &mut World, id: EntityId, status: Status) -> Result<(), EntityError> {
    let tick = last_tick(world);
    in_transaction(world, tick, |tx| tx.set_status(id, status))
}

#[test]
fn registered_types_read_back_with_version_properties_and_units() {
    let mut world = World::new();

    let zorp = EntityType {
        name: "Zorp".to_string(),
        version: 3,
        properties: vec![
            Property {
                name: "alive".to_string(),
                value_type: ValueType::Boolean,
                optional: false,
                default: Value::Boolean(true).into(),
                unit: None,
                mutable: true,
            },
            Property {
                name: "count".to_string(),
                value_type: ValueType::Integer {
                    min: Some(-5),
                    max: Some(10),
                },
                optional: false,
                default: Value::Integer(2).into(),
                unit: Some("widgets".to_string()),
                mutable: false,
            },
            Property {
                name: "ratio".to_string(),
                value_type: ValueType::Float {
                    min: Some(0.5),
                    max: None,
                },
                optional: true,
                default: Value::Null.into(),
                unit: Some("per_flarg".to_string()),
                mutable: true,
            },
        ],
    };
    let blip = EntityType {
        name: "Blip".to_string(),
        version: 1,
        properties: vec![
            Property {
                name: "label".to_string(),
                value_type: ValueType::String,
                optional: false,
                default: Value::String("x".to_string()).into(),
                unit: None,
                mutable: true,
            },
            Property {
                name: "colour".to_string(),
                value_type: ValueType::Enumeration {
                    allowed: vec!["red".to_string(), "teal".to_string()],
                },
                optional: false,
                default: Value::Enumeration("teal".to_string()).into(),
                unit: None,
                mutable: true,
            },
            Property {
                name: "parent".to_string(),
                value_type: ValueType::Reference,
                optional: true,
                default: Value::Null.into(),
                unit: None,
                mutable: true,
            },
        ],
    };

    world.register_type(zorp.clone()).unwrap();
    world.register_type(blip.clone()).unwrap();

    assert_eq!(world.entity_type("Zorp"), Some(&zorp));
    assert_eq!(world.entity_type("Blip"), Some(&blip));
    assert_eq!(world.entity_type("Nope"), None);
}

fn flag(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Boolean,
        optional: false,
        default: Value::Boolean(false).into(),
        unit: None,
        mutable: true,
    }
}

fn entity_type(name: &str, version: u32, properties: Vec<Property>) -> EntityType {
    EntityType {
        name: name.to_string(),
        version,
        properties,
    }
}

#[test]
fn bad_type_and_property_names_are_refused_and_nothing_is_registered() {
    let mut world = World::new();

    assert_eq!(
        world.register_type(entity_type("", 1, vec![flag("a")])),
        Err(RegistrationError::EmptyTypeName)
    );
    assert_eq!(world.entity_type(""), None);

    let original = entity_type("Zorp", 1, vec![flag("a")]);
    world.register_type(original.clone()).unwrap();
    assert_eq!(
        world.register_type(entity_type("Zorp", 2, vec![flag("b")])),
        Err(RegistrationError::DuplicateTypeName("Zorp".to_string()))
    );
    assert_eq!(world.entity_type("Zorp"), Some(&original));

    assert_eq!(
        world.register_type(entity_type("Blip", 1, vec![flag("a"), flag("")])),
        Err(RegistrationError::EmptyPropertyName)
    );
    assert_eq!(world.entity_type("Blip"), None);

    assert_eq!(
        world.register_type(entity_type(
            "Quux",
            1,
            vec![flag("a"), flag("b"), flag("a")]
        )),
        Err(RegistrationError::DuplicatePropertyName("a".to_string()))
    );
    assert_eq!(world.entity_type("Quux"), None);
}

fn constrained(value_type: ValueType, default: Value) -> Property {
    Property {
        name: "p".to_string(),
        value_type,
        optional: true,
        default: default.into(),
        unit: None,
        mutable: true,
    }
}

fn float_bounds(min: f64, max: f64) -> ValueType {
    ValueType::Float {
        min: Some(min),
        max: Some(max),
    }
}

fn enumeration(allowed: &[&str]) -> ValueType {
    ValueType::Enumeration {
        allowed: allowed.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn bad_constraints_are_refused_and_equal_bounds_are_accepted() {
    let mut world = World::new();
    let p = || "p".to_string();
    let refused = [
        (
            ValueType::Integer {
                min: Some(5),
                max: Some(4),
            },
            RegistrationError::MinimumAboveMaximum(p()),
        ),
        (
            float_bounds(2.5, 2.4),
            RegistrationError::MinimumAboveMaximum(p()),
        ),
        (
            float_bounds(f64::NAN, 1.0),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            float_bounds(0.0, f64::NAN),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            float_bounds(f64::INFINITY, 1.0),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            float_bounds(0.0, f64::INFINITY),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            float_bounds(f64::NEG_INFINITY, 1.0),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            float_bounds(0.0, f64::NEG_INFINITY),
            RegistrationError::NonFiniteBound(p()),
        ),
        (
            enumeration(&[]),
            RegistrationError::NoEnumerationValues(p()),
        ),
        (
            enumeration(&["red", "teal", "red"]),
            RegistrationError::DuplicateEnumerationValue(p()),
        ),
    ];
    for (i, (value_type, error)) in refused.into_iter().enumerate() {
        let name = format!("Bad{i}");
        let result = world.register_type(entity_type(
            &name,
            1,
            vec![constrained(value_type, Value::Null)],
        ));
        assert_eq!(result, Err(error), "case {i}");
        assert_eq!(world.entity_type(&name), None, "case {i}");
    }

    let equal_bounds = entity_type(
        "Equal",
        1,
        vec![
            constrained(
                ValueType::Integer {
                    min: Some(3),
                    max: Some(3),
                },
                Value::Integer(3),
            ),
            Property {
                name: "q".to_string(),
                ..constrained(float_bounds(1.5, 1.5), Value::Float(1.5))
            },
        ],
    );
    world.register_type(equal_bounds.clone()).unwrap();
    assert_eq!(world.entity_type("Equal"), Some(&equal_bounds));
}

fn property(value_type: ValueType, optional: bool, default: Value) -> Property {
    Property {
        optional,
        ..constrained(value_type, default)
    }
}

fn int_range() -> ValueType {
    ValueType::Integer {
        min: Some(0),
        max: Some(10),
    }
}

#[test]
fn defaults_that_break_their_own_property_are_refused() {
    use ValueError::{NotAllowed, NotFinite, NullNotAllowed, OutOfRange, WrongType};

    let mut world = World::new();
    let colours = || enumeration(&["red", "teal"]);
    let s = |text: &str| text.to_string();

    // (value type, optional, default, reason)
    let refused = [
        // Null on a required property of each value type.
        (ValueType::Boolean, false, Value::Null, NullNotAllowed),
        (int_any(), false, Value::Null, NullNotAllowed),
        (float_any(), false, Value::Null, NullNotAllowed),
        (ValueType::String, false, Value::Null, NullNotAllowed),
        (colours(), false, Value::Null, NullNotAllowed),
        (ValueType::Reference, false, Value::Null, NullNotAllowed),
        // Wrong type.
        (ValueType::Boolean, false, Value::Integer(1), WrongType),
        (int_any(), false, Value::Float(1.0), WrongType),
        (int_any(), false, Value::Boolean(true), WrongType),
        (float_any(), false, Value::Integer(1), WrongType),
        (
            ValueType::String,
            false,
            Value::Enumeration(s("red")),
            WrongType,
        ),
        (colours(), false, Value::String(s("red")), WrongType),
        // Out of range.
        (int_range(), false, Value::Integer(-1), OutOfRange),
        (int_range(), false, Value::Integer(11), OutOfRange),
        (
            float_bounds(0.0, 1.0),
            false,
            Value::Float(-0.5),
            OutOfRange,
        ),
        (float_bounds(0.0, 1.0), false, Value::Float(1.5), OutOfRange),
        // Not finite, with and without bounds.
        (float_any(), false, Value::Float(f64::NAN), NotFinite),
        (float_any(), false, Value::Float(f64::INFINITY), NotFinite),
        (
            float_any(),
            false,
            Value::Float(f64::NEG_INFINITY),
            NotFinite,
        ),
        (
            float_bounds(0.0, 1.0),
            false,
            Value::Float(f64::NAN),
            NotFinite,
        ),
        (
            float_bounds(0.0, 1.0),
            false,
            Value::Float(f64::INFINITY),
            NotFinite,
        ),
        (
            float_bounds(0.0, 1.0),
            false,
            Value::Float(f64::NEG_INFINITY),
            NotFinite,
        ),
        // Not in the enumeration.
        (colours(), false, Value::Enumeration(s("blue")), NotAllowed),
        // Optional properties still check non-null defaults.
        (int_any(), true, Value::Float(1.0), WrongType),
        (int_range(), true, Value::Integer(11), OutOfRange),
        (float_any(), true, Value::Float(f64::NAN), NotFinite),
        (colours(), true, Value::Enumeration(s("blue")), NotAllowed),
    ];
    for (i, (value_type, optional, default, reason)) in refused.into_iter().enumerate() {
        let name = format!("Bad{i}");
        let result = world.register_type(entity_type(
            &name,
            1,
            vec![property(value_type, optional, default)],
        ));
        let error = RegistrationError::InvalidDefault {
            property: s("p"),
            reason,
        };
        assert_eq!(result, Err(error), "case {i}");
        assert_eq!(world.entity_type(&name), None, "case {i}");
    }

    let named = |name: &str, value_type, default| Property {
        name: s(name),
        ..property(value_type, false, default)
    };
    let at_bounds = entity_type(
        "AtBounds",
        1,
        vec![
            named("int_min", int_range(), Value::Integer(0)),
            named("int_max", int_range(), Value::Integer(10)),
            named("float_min", float_bounds(0.0, 1.0), Value::Float(0.0)),
            named("float_max", float_bounds(0.0, 1.0), Value::Float(1.0)),
        ],
    );
    world.register_type(at_bounds.clone()).unwrap();
    assert_eq!(world.entity_type("AtBounds"), Some(&at_bounds));
}

fn field(name: &str, value_type: ValueType, optional: bool, default: Value) -> Property {
    Property {
        name: name.to_string(),
        ..property(value_type, optional, default)
    }
}

fn int_any() -> ValueType {
    ValueType::Integer {
        min: None,
        max: None,
    }
}

fn float_any() -> ValueType {
    ValueType::Float {
        min: None,
        max: None,
    }
}

const CELL_FIELDS: [&str; 11] = [
    "flag", "count", "ratio", "label", "colour", "link", "o_flag", "o_count", "o_ratio", "o_label",
    "o_colour",
];

fn read(world: &World, id: EntityId, names: &[&str]) -> Vec<Value> {
    names
        .iter()
        .map(|name| world.property(id, name).unwrap())
        .collect()
}

#[test]
fn created_entities_hold_given_values_and_defaults_for_the_rest() {
    let mut world = World::new();
    let colours = || enumeration(&["red", "teal"]);
    let cell = entity_type(
        "Cell",
        1,
        vec![
            field("flag", ValueType::Boolean, false, Value::Boolean(false)),
            Property {
                mutable: false,
                ..field("count", int_any(), false, Value::Integer(7))
            },
            field("ratio", float_any(), false, Value::Float(0.5)),
            field(
                "label",
                ValueType::String,
                false,
                Value::String("none".to_string()),
            ),
            field(
                "colour",
                colours(),
                false,
                Value::Enumeration("red".to_string()),
            ),
            field("link", ValueType::Reference, true, Value::Null),
            field("o_flag", ValueType::Boolean, true, Value::Null),
            field("o_count", int_any(), true, Value::Null),
            field("o_ratio", float_any(), true, Value::Null),
            field("o_label", ValueType::String, true, Value::Null),
            field("o_colour", colours(), true, Value::Null),
        ],
    );
    let thing = entity_type(
        "Thing",
        2,
        vec![
            field("size", int_any(), false, Value::Integer(1)),
            field("maybe", int_any(), true, Value::Integer(4)),
            field("link", ValueType::Reference, true, Value::Null),
        ],
    );
    world.register_type(cell).unwrap();
    world.register_type(thing).unwrap();

    let a = create(&mut world, "Cell", 5, &[]).unwrap();
    let t1 = create(&mut world, "Thing", 6, &[("size", Value::Integer(99))]).unwrap();
    let b = create(
        &mut world,
        "Cell",
        7,
        &[
            ("flag", Value::Boolean(true)),
            ("count", Value::Integer(i64::MAX)),
            ("ratio", Value::Float(-2.25)),
            ("label", Value::String("hello".to_string())),
            ("colour", Value::Enumeration("teal".to_string())),
            ("link", Value::Reference(a)),
            ("o_flag", Value::Boolean(true)),
            ("o_count", Value::Integer(i64::MIN)),
            ("o_ratio", Value::Float(1.5)),
            ("o_label", Value::String(String::new())),
            ("o_colour", Value::Enumeration("teal".to_string())),
        ],
    )
    .unwrap();
    let c = create(
        &mut world,
        "Cell",
        8,
        &[
            ("flag", Value::Boolean(true)),
            ("o_flag", Value::Null),
            ("o_count", Value::Null),
            ("o_ratio", Value::Null),
            ("o_label", Value::Null),
            ("o_colour", Value::Null),
        ],
    )
    .unwrap();
    let t2 = create(
        &mut world,
        "Thing",
        9,
        &[("maybe", Value::Null), ("link", Value::Reference(b))],
    )
    .unwrap();

    let facts = |id| {
        (
            world.type_name(id).unwrap(),
            world.created_at(id).unwrap(),
            world.status(id).unwrap(),
        )
    };
    assert_eq!(facts(a), ("Cell", 5, Status::Created));
    assert_eq!(facts(t1), ("Thing", 6, Status::Created));
    assert_eq!(facts(b), ("Cell", 7, Status::Created));
    assert_eq!(facts(c), ("Cell", 8, Status::Created));
    assert_eq!(facts(t2), ("Thing", 9, Status::Created));

    let null = || Value::Null;
    assert_eq!(
        read(&world, a, &CELL_FIELDS),
        vec![
            Value::Boolean(false),
            Value::Integer(7),
            Value::Float(0.5),
            Value::String("none".to_string()),
            Value::Enumeration("red".to_string()),
            null(),
            null(),
            null(),
            null(),
            null(),
            null(),
        ]
    );
    assert_eq!(
        read(&world, b, &CELL_FIELDS),
        vec![
            Value::Boolean(true),
            Value::Integer(i64::MAX),
            Value::Float(-2.25),
            Value::String("hello".to_string()),
            Value::Enumeration("teal".to_string()),
            Value::Reference(a),
            Value::Boolean(true),
            Value::Integer(i64::MIN),
            Value::Float(1.5),
            Value::String(String::new()),
            Value::Enumeration("teal".to_string()),
        ]
    );
    assert_eq!(
        read(&world, c, &CELL_FIELDS),
        vec![
            Value::Boolean(true),
            Value::Integer(7),
            Value::Float(0.5),
            Value::String("none".to_string()),
            Value::Enumeration("red".to_string()),
            null(),
            null(),
            null(),
            null(),
            null(),
            null(),
        ]
    );
    let thing_fields = ["size", "maybe", "link"];
    assert_eq!(
        read(&world, t1, &thing_fields),
        vec![Value::Integer(99), Value::Integer(4), null()]
    );
    assert_eq!(
        read(&world, t2, &thing_fields),
        vec![Value::Integer(1), null(), Value::Reference(b)]
    );

    let ids: Vec<EntityId> = world.entity_ids().collect();
    assert_eq!(ids, vec![a, t1, b, c, t2]);
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
}

type Refusal<'a> = (&'a str, Vec<(&'a str, Value)>, EntityError);

const GUARDED_FIELDS: [&str; 6] = ["count", "ratio", "colour", "link", "label", "flag"];

fn world_with_guarded() -> World {
    let mut world = World::new();
    world
        .register_type(entity_type(
            "Guarded",
            1,
            vec![
                field("count", int_range(), false, Value::Integer(1)),
                field("ratio", float_bounds(0.0, 1.0), false, Value::Float(0.5)),
                field(
                    "colour",
                    enumeration(&["red", "teal"]),
                    false,
                    Value::Enumeration("red".to_string()),
                ),
                field("link", ValueType::Reference, true, Value::Null),
                field(
                    "label",
                    ValueType::String,
                    false,
                    Value::String("x".to_string()),
                ),
                field("flag", ValueType::Boolean, false, Value::Boolean(false)),
            ],
        ))
        .unwrap();
    world
}

#[test]
fn refused_creations_change_nothing_and_use_up_no_id() {
    let mut world = world_with_guarded();
    let mut control = world_with_guarded();
    let first = create(&mut world, "Guarded", 1, &[("count", Value::Integer(3))]).unwrap();
    assert_eq!(
        create(&mut control, "Guarded", 1, &[("count", Value::Integer(3))]).unwrap(),
        first
    );
    let first_values = read(&world, first, &GUARDED_FIELDS);

    // An id issued by a bigger world that this world never issued.
    let mut other = world_with_guarded();
    let ghost = (0..100)
        .map(|_| create(&mut other, "Guarded", 1, &[]).unwrap())
        .last()
        .unwrap();

    let invalid = |property: &str, reason| EntityError::InvalidValue {
        property: property.to_string(),
        reason,
    };
    let text = |s: &str| Value::String(s.to_string());
    let valid_first = ("flag", Value::Boolean(true));
    let nan = Value::Float(f64::NAN);
    let refusals: Vec<Refusal> = vec![
        ("Nope", vec![], EntityError::UnknownType("Nope".to_string())),
        (
            "Guarded",
            vec![valid_first.clone(), ("zzz", Value::Integer(1))],
            EntityError::UnknownProperty("zzz".to_string()),
        ),
        (
            "Guarded",
            vec![("count", Value::Integer(2)), ("count", Value::Integer(3))],
            EntityError::DuplicateProperty("count".to_string()),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("count", Value::Boolean(true))],
            invalid("count", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("ratio", Value::Integer(1))],
            invalid("ratio", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![
                valid_first.clone(),
                ("label", Value::Enumeration("x".to_string())),
            ],
            invalid("label", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("colour", text("red"))],
            invalid("colour", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("flag", Value::Integer(1))],
            invalid("flag", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("link", Value::Integer(1))],
            invalid("link", ValueError::WrongType),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("count", Value::Null)],
            invalid("count", ValueError::NullNotAllowed),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("label", Value::Null)],
            invalid("label", ValueError::NullNotAllowed),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("count", Value::Integer(11))],
            invalid("count", ValueError::OutOfRange),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("count", Value::Integer(-1))],
            invalid("count", ValueError::OutOfRange),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("ratio", Value::Float(1.5))],
            invalid("ratio", ValueError::OutOfRange),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("ratio", Value::Float(-0.5))],
            invalid("ratio", ValueError::OutOfRange),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("ratio", nan)],
            invalid("ratio", ValueError::NotFinite),
        ),
        (
            "Guarded",
            vec![valid_first.clone(), ("ratio", Value::Float(f64::INFINITY))],
            invalid("ratio", ValueError::NotFinite),
        ),
        (
            "Guarded",
            vec![
                valid_first.clone(),
                ("ratio", Value::Float(f64::NEG_INFINITY)),
            ],
            invalid("ratio", ValueError::NotFinite),
        ),
        (
            "Guarded",
            vec![
                valid_first.clone(),
                ("colour", Value::Enumeration("blue".to_string())),
            ],
            invalid("colour", ValueError::NotAllowed),
        ),
        (
            "Guarded",
            vec![valid_first, ("link", Value::Reference(ghost))],
            invalid("link", ValueError::ReferenceNotFound),
        ),
    ];

    for (i, (type_name, values, expected)) in refusals.into_iter().enumerate() {
        let ids_before: Vec<EntityId> = world.entity_ids().collect();
        assert_eq!(
            create(&mut world, type_name, 60 + i as u64, &values),
            Err(expected),
            "case {i}"
        );
        assert_eq!(
            world.entity_ids().collect::<Vec<_>>(),
            ids_before,
            "case {i}"
        );
        assert_eq!(
            read(&world, first, &GUARDED_FIELDS),
            first_values,
            "case {i}"
        );

        // The next success gets the id right after the last one, as in the control world.
        let given = [("count", Value::Integer(i as i64 % 10))];
        let id = create(&mut world, "Guarded", 60 + i as u64, &given).unwrap();
        let control_id = create(&mut control, "Guarded", 60 + i as u64, &given).unwrap();
        assert_eq!(id, control_id, "case {i}");
        assert_eq!(
            read(&world, id, &GUARDED_FIELDS),
            read(&control, id, &GUARDED_FIELDS),
            "case {i}"
        );
        assert_eq!(world.created_at(id).unwrap(), 60 + i as u64, "case {i}");
        assert_eq!(
            world.entity_ids().collect::<Vec<_>>(),
            control.entity_ids().collect::<Vec<_>>(),
            "case {i}"
        );
    }

    // Reference defaults: any entity default is refused; a non-reference one is the wrong type.
    let mut reference_default = |name: &str, optional: bool, default: Value, reason: ValueError| {
        let result = world.register_type(entity_type(
            name,
            1,
            vec![field("link", ValueType::Reference, optional, default)],
        ));
        let error = RegistrationError::InvalidDefault {
            property: "link".to_string(),
            reason,
        };
        assert_eq!(result, Err(error), "{name}");
        assert_eq!(world.entity_type(name), None, "{name}");
    };
    reference_default(
        "R1",
        true,
        Value::Reference(first),
        ValueError::ReferenceDefault,
    );
    reference_default(
        "R2",
        false,
        Value::Reference(first),
        ValueError::ReferenceDefault,
    );
    reference_default("R3", true, Value::Integer(1), ValueError::WrongType);
    reference_default("R4", false, Value::Integer(1), ValueError::WrongType);
}

const MIXED_FIELDS: [&str; 8] = ["flag", "n", "r", "s", "e", "link", "req", "fixed"];

fn world_with_mixed() -> World {
    let mut world = World::new();
    world
        .register_type(entity_type(
            "Mixed",
            1,
            vec![
                field("flag", ValueType::Boolean, true, Value::Null),
                field("n", int_range(), true, Value::Null),
                field("r", float_bounds(0.0, 1.0), true, Value::Null),
                field("s", ValueType::String, true, Value::Null),
                field("e", enumeration(&["red", "teal"]), true, Value::Null),
                field("link", ValueType::Reference, true, Value::Null),
                field("req", int_range(), false, Value::Integer(1)),
                Property {
                    mutable: false,
                    ..field("fixed", int_any(), false, Value::Integer(5))
                },
            ],
        ))
        .unwrap();
    world
}

#[test]
fn mutable_properties_change_and_bad_changes_are_refused_without_effect() {
    let mut world = world_with_mixed();
    let x = create(&mut world, "Mixed", 1, &[]).unwrap();
    let y = create(&mut world, "Mixed", 2, &[]).unwrap();
    let mut other = world_with_mixed();
    let ghost = (0..100)
        .map(|_| create(&mut other, "Mixed", 1, &[]).unwrap())
        .last()
        .unwrap();

    let mut x_expected = vec![
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Null,
        Value::Integer(1),
        Value::Integer(5),
    ];
    let y_expected = x_expected.clone();

    let forward = vec![
        Value::Boolean(true),
        Value::Integer(10),
        Value::Float(0.25),
        Value::String("hi".to_string()),
        Value::Enumeration("teal".to_string()),
        Value::Reference(x),
        Value::Integer(0),
    ];
    let nulls = vec![Value::Null; 6];
    // Set every mutable property, clear every optional one, then set them all again.
    for values in [forward.clone(), nulls, forward] {
        for (index, value) in values.into_iter().enumerate() {
            change(&mut world, x, MIXED_FIELDS[index], value.clone()).unwrap();
            x_expected[index] = value;
            assert_eq!(read(&world, x, &MIXED_FIELDS), x_expected);
            assert_eq!(read(&world, y, &MIXED_FIELDS), y_expected);
        }
    }

    let invalid = |property: &str, reason| EntityError::InvalidValue {
        property: property.to_string(),
        reason,
    };
    let refusals = [
        (
            x,
            "fixed",
            Value::Integer(6),
            EntityError::ImmutableProperty("fixed".to_string()),
        ),
        (
            x,
            "zzz",
            Value::Integer(1),
            EntityError::UnknownProperty("zzz".to_string()),
        ),
        (
            ghost,
            "req",
            Value::Integer(1),
            EntityError::UnknownEntity(ghost),
        ),
        (
            x,
            "flag",
            Value::Integer(1),
            invalid("flag", ValueError::WrongType),
        ),
        (
            x,
            "n",
            Value::Boolean(true),
            invalid("n", ValueError::WrongType),
        ),
        (
            x,
            "r",
            Value::Integer(1),
            invalid("r", ValueError::WrongType),
        ),
        (
            x,
            "s",
            Value::Enumeration("a".to_string()),
            invalid("s", ValueError::WrongType),
        ),
        (
            x,
            "e",
            Value::String("red".to_string()),
            invalid("e", ValueError::WrongType),
        ),
        (
            x,
            "link",
            Value::Integer(1),
            invalid("link", ValueError::WrongType),
        ),
        (
            x,
            "req",
            Value::Null,
            invalid("req", ValueError::NullNotAllowed),
        ),
        (
            x,
            "n",
            Value::Integer(11),
            invalid("n", ValueError::OutOfRange),
        ),
        (
            x,
            "n",
            Value::Integer(-1),
            invalid("n", ValueError::OutOfRange),
        ),
        (
            x,
            "r",
            Value::Float(1.5),
            invalid("r", ValueError::OutOfRange),
        ),
        (
            x,
            "r",
            Value::Float(-0.5),
            invalid("r", ValueError::OutOfRange),
        ),
        (
            x,
            "r",
            Value::Float(f64::NAN),
            invalid("r", ValueError::NotFinite),
        ),
        (
            x,
            "r",
            Value::Float(f64::INFINITY),
            invalid("r", ValueError::NotFinite),
        ),
        (
            x,
            "r",
            Value::Float(f64::NEG_INFINITY),
            invalid("r", ValueError::NotFinite),
        ),
        (
            x,
            "e",
            Value::Enumeration("blue".to_string()),
            invalid("e", ValueError::NotAllowed),
        ),
        (
            x,
            "link",
            Value::Reference(ghost),
            invalid("link", ValueError::ReferenceNotFound),
        ),
    ];
    for (i, (id, name, value, expected)) in refusals.into_iter().enumerate() {
        assert_eq!(
            change(&mut world, id, name, value),
            Err(expected),
            "case {i}"
        );
        assert_eq!(read(&world, x, &MIXED_FIELDS), x_expected, "case {i}");
        assert_eq!(read(&world, y, &MIXED_FIELDS), y_expected, "case {i}");
    }

    let unknown = Err(EntityError::UnknownEntity(ghost));
    assert_eq!(
        world.property(ghost, "req"),
        unknown.clone().map(|()| Value::Null)
    );
    assert_eq!(world.type_name(ghost), unknown.clone().map(|()| ""));
    assert_eq!(world.created_at(ghost), unknown.clone().map(|()| 0));
    assert_eq!(world.status(ghost), unknown.map(|()| Status::Created));
    assert_eq!(
        world.property(x, "zzz"),
        Err(EntityError::UnknownProperty("zzz".to_string()))
    );
}

fn status_of(index: usize) -> Status {
    match index {
        0 => Status::Created,
        1 => Status::Active,
        2 => Status::Inactive,
        3 => Status::Ended,
        _ => Status::Archived,
    }
}

/// Legal steps that take a fresh entity from Created to the status at `index`.
fn path_to(index: usize) -> Vec<Status> {
    match index {
        0 => vec![],
        1 => vec![Status::Active],
        2 => vec![Status::Active, Status::Inactive],
        3 => vec![Status::Ended],
        _ => vec![Status::Ended, Status::Archived],
    }
}

#[test]
fn only_the_lifecycle_table_transitions_succeed_and_nothing_is_deleted() {
    let mut world = World::new();
    world
        .register_type(entity_type("Life", 1, vec![flag("a")]))
        .unwrap();
    let bystander = create(&mut world, "Life", 0, &[]).unwrap();

    let allowed = [
        (Status::Created, Status::Active),
        (Status::Created, Status::Ended),
        (Status::Active, Status::Inactive),
        (Status::Active, Status::Ended),
        (Status::Inactive, Status::Active),
        (Status::Inactive, Status::Ended),
        (Status::Ended, Status::Archived),
    ];

    let mut made = vec![bystander];
    for from in 0..5 {
        for to in 0..5 {
            let id = create(&mut world, "Life", 1, &[]).unwrap();
            made.push(id);
            for step in path_to(from) {
                transition(&mut world, id, step).unwrap();
            }
            assert_eq!(world.status(id), Ok(status_of(from)), "{from} to {to}");

            let result = transition(&mut world, id, status_of(to));
            if allowed.contains(&(status_of(from), status_of(to))) {
                assert_eq!(result, Ok(()), "{from} to {to}");
                assert_eq!(world.status(id), Ok(status_of(to)), "{from} to {to}");
            } else {
                let error = EntityError::InvalidTransition {
                    from: status_of(from),
                    to: status_of(to),
                };
                assert_eq!(result, Err(error), "{from} to {to}");
                assert_eq!(world.status(id), Ok(status_of(from)), "{from} to {to}");
            }
            assert_eq!(
                world.status(bystander),
                Ok(Status::Created),
                "{from} to {to}"
            );
        }
    }

    let mut other = World::new();
    other
        .register_type(entity_type("Life", 1, vec![flag("a")]))
        .unwrap();
    let ghost = (0..100)
        .map(|_| create(&mut other, "Life", 0, &[]).unwrap())
        .last()
        .unwrap();
    assert_eq!(
        transition(&mut world, ghost, Status::Active),
        Err(EntityError::UnknownEntity(ghost))
    );

    // Ended and archived entities are still listed, and ids are never reused.
    assert_eq!(world.entity_ids().collect::<Vec<_>>(), made);
    let fresh = create(&mut world, "Life", 2, &[]).unwrap();
    assert!(made.iter().all(|id| *id < fresh));
    assert_eq!(world.status(fresh), Ok(Status::Created));
}

const NODE_FIELDS: [&str; 3] = ["link", "n", "label"];

fn world_with_node() -> World {
    let mut world = World::new();
    world
        .register_type(entity_type(
            "Node",
            1,
            vec![
                field("link", ValueType::Reference, true, Value::Null),
                field("n", int_range(), false, Value::Integer(1)),
                field("label", ValueType::String, true, Value::Null),
            ],
        ))
        .unwrap();
    world
}

/// References to, and changes of, entities that are not closed all work.
fn open_entities_accept_references_and_changes(world: &mut World) {
    let created = create(world, "Node", 1, &[]).unwrap();
    let active = create(world, "Node", 1, &[]).unwrap();
    transition(world, active, Status::Active).unwrap();
    let inactive = create(world, "Node", 1, &[]).unwrap();
    transition(world, inactive, Status::Active).unwrap();
    transition(world, inactive, Status::Inactive).unwrap();
    for target in [created, active, inactive] {
        let holder = create(world, "Node", 2, &[("link", Value::Reference(target))]).unwrap();
        assert_eq!(world.property(holder, "link"), Ok(Value::Reference(target)));
        let other = create(world, "Node", 2, &[]).unwrap();
        change(world, other, "link", Value::Reference(target)).unwrap();
        assert_eq!(world.property(other, "link"), Ok(Value::Reference(target)));
        change(world, target, "n", Value::Integer(6)).unwrap();
        assert_eq!(world.property(target, "n"), Ok(Value::Integer(6)));
    }
}

/// Ticks may not go backwards, so each round starts later: `base`, then `base + 1`.
fn create_trio(world: &mut World, base: u64) -> (EntityId, EntityId, EntityId) {
    let target = create(
        world,
        "Node",
        base,
        &[
            ("n", Value::Integer(4)),
            ("label", Value::String("tt".to_string())),
        ],
    )
    .unwrap();
    let holder = create(
        world,
        "Node",
        base + 1,
        &[("n", Value::Integer(2)), ("link", Value::Reference(target))],
    )
    .unwrap();
    let free = create(world, "Node", base + 1, &[]).unwrap();
    (target, holder, free)
}

#[test]
fn ended_and_archived_entities_stay_readable_but_are_frozen_and_unreferenceable() {
    let mut world = world_with_node();
    let mut control = world_with_node();
    open_entities_accept_references_and_changes(&mut world);
    open_entities_accept_references_and_changes(&mut control);

    let reference_closed = || EntityError::InvalidValue {
        property: "link".to_string(),
        reason: ValueError::ReferenceClosed,
    };

    for archived in [false, true] {
        let case = if archived { "archived" } else { "ended" };
        let base = if archived { 40 } else { 7 };
        let (target, holder, free) = create_trio(&mut world, base);
        assert_eq!(
            create_trio(&mut control, base),
            (target, holder, free),
            "{case}"
        );
        let before = read(&world, target, &NODE_FIELDS);
        assert_eq!(
            before,
            vec![
                Value::Null,
                Value::Integer(4),
                Value::String("tt".to_string())
            ]
        );

        for w in [&mut world, &mut control] {
            transition(w, target, Status::Ended).unwrap();
            if archived {
                transition(w, target, Status::Archived).unwrap();
            }
        }
        let status = if archived {
            Status::Archived
        } else {
            Status::Ended
        };

        // Still readable, exactly as before.
        assert_eq!(world.type_name(target), Ok("Node"), "{case}");
        assert_eq!(world.created_at(target), Ok(base), "{case}");
        assert_eq!(world.status(target), Ok(status), "{case}");
        assert_eq!(read(&world, target, &NODE_FIELDS), before, "{case}");

        // Frozen.
        assert_eq!(
            change(&mut world, target, "n", Value::Integer(5)),
            Err(EntityError::EntityClosed(target)),
            "{case}"
        );
        assert_eq!(read(&world, target, &NODE_FIELDS), before, "{case}");
        assert_eq!(world.status(target), Ok(status), "{case}");

        // No new reference to it, at creation or by change.
        let ids_before: Vec<EntityId> = world.entity_ids().collect();
        assert_eq!(
            create(
                &mut world,
                "Node",
                base + 2,
                &[("link", Value::Reference(target))]
            ),
            Err(reference_closed()),
            "{case}"
        );
        assert_eq!(world.entity_ids().collect::<Vec<_>>(), ids_before, "{case}");
        assert_eq!(
            change(&mut world, free, "link", Value::Reference(target)),
            Err(reference_closed()),
            "{case}"
        );
        assert_eq!(world.property(free, "link"), Ok(Value::Null), "{case}");

        // An older reference still resolves, and its holder stays editable.
        assert_eq!(world.property(holder, "link"), Ok(Value::Reference(target)));
        change(&mut world, holder, "n", Value::Integer(3)).unwrap();
        change(&mut control, holder, "n", Value::Integer(3)).unwrap();
        assert_eq!(world.property(holder, "n"), Ok(Value::Integer(3)), "{case}");
        assert_eq!(world.property(holder, "link"), Ok(Value::Reference(target)));
        assert_eq!(
            change(&mut world, holder, "link", Value::Reference(target)),
            Err(reference_closed()),
            "{case}"
        );
        assert_eq!(world.property(holder, "link"), Ok(Value::Reference(target)));
        change(&mut world, holder, "link", Value::Null).unwrap();
        change(&mut control, holder, "link", Value::Null).unwrap();
        assert_eq!(world.property(holder, "link"), Ok(Value::Null), "{case}");

        // The refusals used up no id.
        let next = create(&mut world, "Node", base + 13, &[]).unwrap();
        assert_eq!(
            create(&mut control, "Node", base + 13, &[]).unwrap(),
            next,
            "{case}"
        );
        assert_eq!(
            world.entity_ids().collect::<Vec<_>>(),
            control.entity_ids().collect::<Vec<_>>(),
            "{case}"
        );
    }
}

fn all_value_errors() -> Vec<ValueError> {
    vec![
        ValueError::NullNotAllowed,
        ValueError::WrongType,
        ValueError::NotFinite,
        ValueError::OutOfRange,
        ValueError::NotAllowed,
        ValueError::ReferenceNotFound,
        ValueError::ReferenceClosed,
        ValueError::ReferenceDefault,
    ]
}

fn message(error: &dyn std::error::Error) -> String {
    error.to_string()
}

fn assert_non_empty_and_distinct(mut messages: Vec<String>) {
    assert!(messages.iter().all(|m| !m.is_empty()), "{messages:?}");
    let count = messages.len();
    messages.sort();
    messages.dedup();
    assert_eq!(messages.len(), count, "duplicate messages: {messages:?}");
}

#[test]
fn errors_are_std_errors_with_distinct_messages_that_say_why() {
    let mut world = world_with_node();
    let id = create(&mut world, "Node", 1, &[]).unwrap();
    let (ty, prop) = ("TypeX".to_string(), "prop_x".to_string());

    let mut value_messages = Vec::new();
    for error in all_value_errors() {
        value_messages.push(message(&error));
    }
    assert_non_empty_and_distinct(value_messages);

    let mut registration = vec![
        (RegistrationError::EmptyTypeName, ""),
        (RegistrationError::DuplicateTypeName(ty.clone()), "TypeX"),
        (RegistrationError::EmptyPropertyName, ""),
        (
            RegistrationError::DuplicatePropertyName(prop.clone()),
            "prop_x",
        ),
        (
            RegistrationError::MinimumAboveMaximum(prop.clone()),
            "prop_x",
        ),
        (RegistrationError::NonFiniteBound(prop.clone()), "prop_x"),
        (
            RegistrationError::NoEnumerationValues(prop.clone()),
            "prop_x",
        ),
        (
            RegistrationError::DuplicateEnumerationValue(prop.clone()),
            "prop_x",
        ),
    ];
    for reason in all_value_errors() {
        let reason_message = reason.to_string();
        let error = RegistrationError::InvalidDefault {
            property: prop.clone(),
            reason,
        };
        assert!(message(&error).contains(&reason_message), "{error:?}");
        registration.push((error, "prop_x"));
    }
    let mut messages = Vec::new();
    for (error, name) in &registration {
        let text = message(error);
        assert!(text.contains(name), "{error:?}: {text}");
        messages.push(text);
    }
    assert_non_empty_and_distinct(messages);

    let mut entity = vec![
        (EntityError::UnknownType(ty), "TypeX"),
        (EntityError::UnknownProperty(prop.clone()), "prop_x"),
        (EntityError::UnknownEntity(id), ""),
        (EntityError::DuplicateProperty(prop.clone()), "prop_x"),
        (EntityError::ImmutableProperty(prop.clone()), "prop_x"),
        (
            EntityError::InvalidTransition {
                from: Status::Created,
                to: Status::Archived,
            },
            "",
        ),
        (EntityError::EntityClosed(id), ""),
    ];
    for reason in all_value_errors() {
        let reason_message = reason.to_string();
        let error = EntityError::InvalidValue {
            property: prop.clone(),
            reason,
        };
        assert!(message(&error).contains(&reason_message), "{error:?}");
        entity.push((error, "prop_x"));
    }
    let mut messages = Vec::new();
    for (error, name) in &entity {
        let text = message(error);
        assert!(text.contains(name), "{error:?}: {text}");
        messages.push(text);
    }
    assert_non_empty_and_distinct(messages);
}

fn record<T: std::fmt::Debug>(log: &mut Vec<String>, result: T) {
    log.push(format!("{result:?}"));
}

fn show(value: &Value) -> String {
    match value {
        Value::Float(f) => format!("Float({:#x})", f.to_bits()),
        other => format!("{other:?}"),
    }
}

/// Runs a long mixed sequence on a fresh world; returns every result, then the final state.
fn run_sequence() -> Vec<String> {
    let mut log = Vec::new();
    let mut world = world_with_mixed();
    record(
        &mut log,
        world.register_type(entity_type("Life", 1, vec![flag("a")])),
    );
    record(
        &mut log,
        world.register_type(entity_type("Life", 2, vec![flag("a")])),
    );
    record(&mut log, world.register_type(entity_type("", 1, vec![])));
    record(
        &mut log,
        world.register_type(entity_type(
            "Pair",
            1,
            vec![field("ratio", float_any(), false, Value::Float(0.5))],
        )),
    );

    let m1 = create(
        &mut world,
        "Mixed",
        1,
        &[("flag", Value::Boolean(true)), ("r", Value::Float(0.25))],
    )
    .unwrap();
    let m2 = create(&mut world, "Mixed", 2, &[]).unwrap();
    let l1 = create(&mut world, "Life", 3, &[]).unwrap();
    let p1 = create(&mut world, "Pair", 4, &[("ratio", Value::Float(-0.0))]).unwrap();
    let p2 = create(&mut world, "Pair", 4, &[("ratio", Value::Float(0.0))]).unwrap();
    record(&mut log, [m1, m2, l1, p1, p2]);
    record(
        &mut log,
        create(&mut world, "Mixed", 5, &[("n", Value::Integer(11))]),
    );
    record(&mut log, create(&mut world, "Nope", 5, &[]));
    let m3 = create(&mut world, "Mixed", 6, &[("link", Value::Reference(m1))]);
    record(&mut log, &m3);
    let m3 = m3.unwrap();

    record(&mut log, change(&mut world, m1, "n", Value::Integer(3)));
    record(&mut log, change(&mut world, m1, "fixed", Value::Integer(9)));
    record(
        &mut log,
        change(&mut world, m2, "link", Value::Reference(m1)),
    );
    record(
        &mut log,
        change(&mut world, m1, "r", Value::Float(f64::NAN)),
    );
    record(
        &mut log,
        change(&mut world, p1, "ratio", Value::Float(1e-300)),
    );

    record(&mut log, transition(&mut world, m1, Status::Active));
    record(&mut log, transition(&mut world, m1, Status::Inactive));
    record(&mut log, transition(&mut world, m1, Status::Created));
    record(&mut log, transition(&mut world, l1, Status::Ended));
    record(&mut log, transition(&mut world, l1, Status::Archived));
    record(&mut log, change(&mut world, l1, "a", Value::Boolean(true)));
    record(
        &mut log,
        change(&mut world, m3, "link", Value::Reference(l1)),
    );
    record(&mut log, transition(&mut world, m2, Status::Ended));
    record(
        &mut log,
        create(&mut world, "Mixed", 7, &[("link", Value::Reference(m2))]),
    );
    record(&mut log, create(&mut world, "Pair", 8, &[]));

    for id in world.entity_ids().collect::<Vec<_>>() {
        let type_name = world.type_name(id).unwrap().to_string();
        log.push(format!(
            "{id:?} {type_name} {} {:?}",
            world.created_at(id).unwrap(),
            world.status(id).unwrap()
        ));
        for property in &world.entity_type(&type_name).unwrap().properties {
            let value = world.property(id, &property.name).unwrap();
            log.push(format!("  {} = {}", property.name, show(&value)));
        }
    }
    log
}

#[test]
fn the_same_operations_on_two_fresh_worlds_give_identical_results() {
    let first = run_sequence();
    let second = run_sequence();
    assert_eq!(first, second);
    assert!(first.iter().any(|line| line.starts_with("Ok(")));
    assert!(first.iter().any(|line| line.starts_with("Err(")));
}

fn lower_bounded(min: bool) -> [ValueType; 2] {
    if min {
        [
            ValueType::Integer {
                min: Some(5),
                max: None,
            },
            ValueType::Float {
                min: Some(1.5),
                max: None,
            },
        ]
    } else {
        [
            ValueType::Integer {
                min: None,
                max: Some(5),
            },
            ValueType::Float {
                min: None,
                max: Some(1.5),
            },
        ]
    }
}

#[test]
fn one_sided_bounds_are_enforced_on_one_side_only() {
    let mut world = World::new();
    let [int_min, flt_min] = lower_bounded(true);
    let [int_max, flt_max] = lower_bounded(false);
    let kinds = [
        ("int_min", int_min, Value::Integer(5)),
        ("flt_min", flt_min, Value::Float(1.5)),
        ("int_max", int_max, Value::Integer(5)),
        ("flt_max", flt_max, Value::Float(1.5)),
    ];

    // Defaults: the bound itself is fine, the far side is fine, beyond the bound is refused.
    let fields = |defaults: [Value; 4]| -> Vec<Property> {
        kinds
            .iter()
            .zip(defaults)
            .map(|((name, value_type, _), default)| field(name, value_type.clone(), false, default))
            .collect()
    };
    let at_bound = [
        Value::Integer(5),
        Value::Float(1.5),
        Value::Integer(5),
        Value::Float(1.5),
    ];
    let far_side = [
        Value::Integer(i64::MAX),
        Value::Float(f64::MAX),
        Value::Integer(i64::MIN),
        Value::Float(f64::MIN),
    ];
    let beyond = [
        Value::Integer(4),
        Value::Float(1.4),
        Value::Integer(6),
        Value::Float(1.6),
    ];
    world
        .register_type(entity_type("AtBound", 1, fields(at_bound.clone())))
        .unwrap();
    world
        .register_type(entity_type("FarSide", 1, fields(far_side.clone())))
        .unwrap();
    for (index, (name, value_type, _)) in kinds.iter().enumerate() {
        let result = world.register_type(entity_type(
            "Beyond",
            1,
            vec![field(
                name,
                value_type.clone(),
                false,
                beyond[index].clone(),
            )],
        ));
        let error = RegistrationError::InvalidDefault {
            property: name.to_string(),
            reason: ValueError::OutOfRange,
        };
        assert_eq!(result, Err(error), "{name}");
        assert_eq!(world.entity_type("Beyond"), None, "{name}");
    }

    // Creation and change: bound and far side accepted, beyond refused.
    let invalid = |name: &str| EntityError::InvalidValue {
        property: name.to_string(),
        reason: ValueError::OutOfRange,
    };
    for (index, (name, _, _)) in kinds.iter().enumerate() {
        for accepted in [at_bound[index].clone(), far_side[index].clone()] {
            let id = create(&mut world, "AtBound", 1, &[(name, accepted.clone())]).unwrap();
            assert_eq!(world.property(id, name), Ok(accepted.clone()), "{name}");
            change(&mut world, id, name, at_bound[index].clone()).unwrap();
            change(&mut world, id, name, accepted.clone()).unwrap();
            assert_eq!(world.property(id, name), Ok(accepted), "{name}");
        }
        let id = create(&mut world, "AtBound", 1, &[]).unwrap();
        let ids_before: Vec<EntityId> = world.entity_ids().collect();
        assert_eq!(
            create(&mut world, "AtBound", 1, &[(name, beyond[index].clone())]),
            Err(invalid(name)),
            "{name}"
        );
        assert_eq!(world.entity_ids().collect::<Vec<_>>(), ids_before, "{name}");
        assert_eq!(
            change(&mut world, id, name, beyond[index].clone()),
            Err(invalid(name)),
            "{name}"
        );
        assert_eq!(
            world.property(id, name),
            Ok(at_bound[index].clone()),
            "{name}"
        );
    }

    // A lone non-finite bound is refused.
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (min, max) in [(Some(bad), None), (None, Some(bad))] {
            let result = world.register_type(entity_type(
                "Lone",
                1,
                vec![constrained(ValueType::Float { min, max }, Value::Null)],
            ));
            assert_eq!(
                result,
                Err(RegistrationError::NonFiniteBound("p".to_string())),
                "{min:?} {max:?}"
            );
            assert_eq!(world.entity_type("Lone"), None);
        }
    }
}

#[test]
fn types_with_different_layouts_validate_and_store_their_own_values() {
    let mut world = World::new();
    let a_fields = ["x", "v"];
    let b_fields = ["w", "u", "v"];
    world
        .register_type(entity_type(
            "A",
            1,
            vec![
                field("x", ValueType::Boolean, false, Value::Boolean(false)),
                field("v", int_range(), false, Value::Integer(1)),
            ],
        ))
        .unwrap();
    world
        .register_type(entity_type(
            "B",
            1,
            vec![
                field("w", ValueType::Boolean, false, Value::Boolean(true)),
                field("u", float_any(), false, Value::Float(0.5)),
                field(
                    "v",
                    ValueType::Integer {
                        min: Some(100),
                        max: Some(200),
                    },
                    false,
                    Value::Integer(150),
                ),
            ],
        ))
        .unwrap();
    let a1 = create(&mut world, "A", 1, &[]).unwrap();
    let a2 = create(&mut world, "A", 1, &[]).unwrap();
    let b1 = create(&mut world, "B", 1, &[]).unwrap();
    let b2 = create(&mut world, "B", 1, &[]).unwrap();

    let snapshot = |world: &World| {
        vec![
            read(world, a1, &a_fields),
            read(world, a2, &a_fields),
            read(world, b1, &b_fields),
            read(world, b2, &b_fields),
        ]
    };
    let out_of_range = EntityError::InvalidValue {
        property: "v".to_string(),
        reason: ValueError::OutOfRange,
    };

    let before = snapshot(&world);
    change(&mut world, b1, "v", Value::Integer(120)).unwrap();
    let mut expected = before.clone();
    expected[2][2] = Value::Integer(120);
    assert_eq!(snapshot(&world), expected);

    change(&mut world, a1, "v", Value::Integer(5)).unwrap();
    expected[0][1] = Value::Integer(5);
    assert_eq!(snapshot(&world), expected);

    assert_eq!(
        change(&mut world, a1, "v", Value::Integer(120)),
        Err(out_of_range.clone())
    );
    assert_eq!(
        change(&mut world, b1, "v", Value::Integer(5)),
        Err(out_of_range)
    );
    assert_eq!(snapshot(&world), expected);
}

#[test]
fn check_value_agrees_with_entity_creation() {
    use ValueError::*;
    let s = |text: &str| text.to_string();
    let colours = || enumeration(&["red", "blue"]);
    let cases: Vec<(Property, Value, Result<(), ValueError>)> = vec![
        (
            property(ValueType::Boolean, false, Value::Boolean(false)),
            Value::Boolean(true),
            Ok(()),
        ),
        (
            property(ValueType::Boolean, false, Value::Boolean(false)),
            Value::Integer(1),
            Err(WrongType),
        ),
        (
            property(ValueType::Boolean, false, Value::Boolean(false)),
            Value::Null,
            Err(NullNotAllowed),
        ),
        (
            property(ValueType::Boolean, true, Value::Null),
            Value::Null,
            Ok(()),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Integer(0),
            Ok(()),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Integer(10),
            Ok(()),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Integer(11),
            Err(OutOfRange),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Integer(-1),
            Err(OutOfRange),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Float(1.0),
            Err(WrongType),
        ),
        (
            property(int_range(), false, Value::Integer(1)),
            Value::Null,
            Err(NullNotAllowed),
        ),
        (
            property(int_range(), true, Value::Null),
            Value::Null,
            Ok(()),
        ),
        (
            property(int_any(), false, Value::Integer(0)),
            Value::Integer(i64::MIN),
            Ok(()),
        ),
        (
            property(float_bounds(0.5, 1.5), false, Value::Float(1.0)),
            Value::Float(1.5),
            Ok(()),
        ),
        (
            property(float_bounds(0.5, 1.5), false, Value::Float(1.0)),
            Value::Float(1.6),
            Err(OutOfRange),
        ),
        (
            property(float_bounds(0.5, 1.5), false, Value::Float(1.0)),
            Value::Float(f64::NAN),
            Err(NotFinite),
        ),
        (
            property(float_any(), false, Value::Float(0.0)),
            Value::Float(f64::INFINITY),
            Err(NotFinite),
        ),
        (
            property(float_any(), false, Value::Float(0.0)),
            Value::Float(-2.5),
            Ok(()),
        ),
        (
            property(float_any(), false, Value::Float(0.0)),
            Value::Integer(1),
            Err(WrongType),
        ),
        (
            property(float_any(), true, Value::Null),
            Value::Null,
            Ok(()),
        ),
        (
            property(ValueType::String, false, Value::String(s(""))),
            Value::String(s("hi")),
            Ok(()),
        ),
        (
            property(ValueType::String, false, Value::String(s(""))),
            Value::Enumeration(s("hi")),
            Err(WrongType),
        ),
        (
            property(ValueType::String, false, Value::String(s(""))),
            Value::Null,
            Err(NullNotAllowed),
        ),
        (
            property(ValueType::String, true, Value::Null),
            Value::Null,
            Ok(()),
        ),
        (
            property(colours(), false, Value::Enumeration(s("red"))),
            Value::Enumeration(s("blue")),
            Ok(()),
        ),
        (
            property(colours(), false, Value::Enumeration(s("red"))),
            Value::Enumeration(s("green")),
            Err(NotAllowed),
        ),
        (
            property(colours(), false, Value::Enumeration(s("red"))),
            Value::String(s("red")),
            Err(WrongType),
        ),
        (
            property(colours(), false, Value::Enumeration(s("red"))),
            Value::Null,
            Err(NullNotAllowed),
        ),
        (property(colours(), true, Value::Null), Value::Null, Ok(())),
        (
            property(ValueType::Reference, true, Value::Null),
            Value::Null,
            Ok(()),
        ),
        (
            property(ValueType::Reference, true, Value::Null),
            Value::Integer(1),
            Err(WrongType),
        ),
    ];

    for (index, (prop, value, expected)) in cases.into_iter().enumerate() {
        let case = format!("case {index}: {prop:?} given {value:?}");
        assert_eq!(prop.check_value(&value), expected, "{case}");

        let mut world = World::new();
        world
            .register_type(entity_type(
                "T",
                1,
                vec![field(
                    "p",
                    prop.value_type.clone(),
                    prop.optional,
                    match prop.default.clone() {
                        econlab_kernel::DefaultValue::Fixed(value) => value,
                        other => panic!("not fixed: {other:?}"),
                    },
                )],
            ))
            .unwrap();
        let created = create(&mut world, "T", 0, &[("p", value)]).map(|_| ());
        let wanted = expected.map_err(|reason| EntityError::InvalidValue {
            property: s("p"),
            reason,
        });
        assert_eq!(created, wanted, "{case}");
    }

    // An actual entity's id: creation accepts it, check_value refuses it as a default.
    let mut world = world_with_node();
    let target = create(&mut world, "Node", 0, &[]).unwrap();
    let link = field("link", ValueType::Reference, true, Value::Null);
    assert_eq!(
        link.check_value(&Value::Reference(target)),
        Err(ReferenceDefault)
    );
    create(&mut world, "Node", 0, &[("link", Value::Reference(target))]).unwrap();
}

#[test]
fn entity_types_come_back_in_registration_order_without_refused_ones() {
    let kind = |name: &str| EntityType {
        name: name.to_string(),
        version: 1,
        properties: vec![],
    };
    let mut world = World::new();
    assert_eq!(world.entity_types().count(), 0);

    let (zorp, apple, mango) = (kind("Zorp"), kind("Apple"), kind("Mango"));
    for t in [&zorp, &apple] {
        world.register_type(t.clone()).unwrap();
    }
    assert!(world.register_type(kind("")).is_err());
    assert!(world.register_type(kind("Zorp")).is_err());
    world.register_type(mango.clone()).unwrap();

    let types: Vec<&EntityType> = world.entity_types().collect();
    assert_eq!(types, [&zorp, &apple, &mango]);
}

#[test]
fn living_lists_the_unended_unarchived_entities_of_one_type_in_identifier_order() {
    let mut world = World::new();
    world.register_type(entity_type("Cell", 1, vec![])).unwrap();
    world
        .register_type(entity_type("Thing", 1, vec![]))
        .unwrap();
    let make = |world: &mut World, name: &str| create(world, name, 0, &[]).unwrap();
    let c1 = make(&mut world, "Cell");
    let t1 = make(&mut world, "Thing");
    let c2 = make(&mut world, "Cell");
    let t2 = make(&mut world, "Thing");
    let c3 = make(&mut world, "Cell");
    let living = |world: &World, name: &str| world.living(name).collect::<Vec<EntityId>>();

    // Created entities count as living.
    assert_eq!(living(&world, "Cell"), vec![c1, c2, c3]);
    assert_eq!(living(&world, "Thing"), vec![t1, t2]);
    assert_eq!(living(&world, "Nothing"), vec![]);

    transition(&mut world, c2, Status::Active).unwrap();
    assert_eq!(living(&world, "Cell"), vec![c1, c2, c3]);
    transition(&mut world, c2, Status::Inactive).unwrap();
    assert_eq!(living(&world, "Cell"), vec![c1, c2, c3]);
    transition(&mut world, c2, Status::Active).unwrap();

    transition(&mut world, c2, Status::Ended).unwrap();
    assert_eq!(living(&world, "Cell"), vec![c1, c3]);
    assert_eq!(living(&world, "Thing"), vec![t1, t2]);
    transition(&mut world, c2, Status::Archived).unwrap();
    assert_eq!(living(&world, "Cell"), vec![c1, c3]);

    // Ending straight from Created, and a later creation lands after the others.
    transition(&mut world, c1, Status::Ended).unwrap();
    let c4 = make(&mut world, "Cell");
    assert_eq!(living(&world, "Cell"), vec![c3, c4]);
    transition(&mut world, t1, Status::Ended).unwrap();
    assert_eq!(living(&world, "Thing"), vec![t2]);
}
