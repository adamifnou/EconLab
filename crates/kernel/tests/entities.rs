use econlab_kernel::{
    EntityId, EntityType, Property, RegistrationError, Status, Value, ValueError, ValueType, World,
};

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
                default: Value::Boolean(true),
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
                default: Value::Integer(2),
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
                default: Value::Null,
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
                default: Value::String("x".to_string()),
                unit: None,
                mutable: true,
            },
            Property {
                name: "colour".to_string(),
                value_type: ValueType::Enumeration {
                    allowed: vec!["red".to_string(), "teal".to_string()],
                },
                optional: false,
                default: Value::Enumeration("teal".to_string()),
                unit: None,
                mutable: true,
            },
            Property {
                name: "parent".to_string(),
                value_type: ValueType::Reference,
                optional: true,
                default: Value::Null,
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
        default: Value::Boolean(false),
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
        default,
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
    let int_any = || ValueType::Integer {
        min: None,
        max: None,
    };
    let float_any = || ValueType::Float {
        min: None,
        max: None,
    };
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

    let a = world.create_entity("Cell", 5, &[]).unwrap();
    let t1 = world
        .create_entity("Thing", 6, &[("size", Value::Integer(99))])
        .unwrap();
    let b = world
        .create_entity(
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
    let c = world
        .create_entity(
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
    let t2 = world
        .create_entity(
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
