use econlab_kernel::{EntityType, Property, Value, ValueType, World};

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
