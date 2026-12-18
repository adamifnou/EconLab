use econlab_kernel::{
    DefaultValue, EntityType, Property, Random, TransactionInfo, Value, ValueType, World,
};

fn property(name: &str, default: DefaultValue) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        optional: false,
        default,
        unit: None,
        mutable: true,
    }
}

#[test]
fn an_entity_created_without_a_ranged_property_draws_it_from_its_own_stream() {
    let seed = 42;
    let (low, high) = (10, 20);
    let mut world = World::with_seed(seed);
    world
        .register_type(EntityType {
            name: "Newcomer".to_string(),
            version: 1,
            properties: vec![
                property("first", Value::Integer(0).into()),
                property("ranged", DefaultValue::Between { low, high }),
            ],
        })
        .unwrap();

    let info = TransactionInfo {
        kind: "test".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    let id = tx.create_entity("Newcomer", &[]).unwrap();
    tx.commit().unwrap();

    let expected = Random::new(seed, "defaults")
        .for_entity(id)
        .split(1)
        .between(low, high)
        .unwrap();
    assert!((low..=high).contains(&expected));
    assert_eq!(world.property(id, "ranged"), Ok(Value::Integer(expected)));
    assert_eq!(world.property(id, "first"), Ok(Value::Integer(0)));
}

#[test]
fn a_ranged_default_that_cannot_hold_is_refused_at_registration() {
    let integer = |min, max| ValueType::Integer { min, max };
    let cases = [
        ("low above high", integer(None, None), 20, 10),
        ("range below min", integer(Some(50), None), 10, 20),
        ("range above max", integer(None, Some(5)), 10, 20),
        ("range straddles max", integer(None, Some(15)), 10, 20),
        ("not an integer", ValueType::Boolean, 10, 20),
    ];
    for (case, value_type, low, high) in cases {
        let mut world = World::new();
        let result = world.register_type(EntityType {
            name: "Newcomer".to_string(),
            version: 1,
            properties: vec![Property {
                name: "ranged".to_string(),
                value_type,
                optional: false,
                default: DefaultValue::Between { low, high },
                unit: None,
                mutable: true,
            }],
        });
        let error = result.expect_err(case);
        let text = error.to_string();
        assert!(text.contains("Newcomer"), "{case}: {text}");
        assert!(text.contains("ranged"), "{case}: {text}");
    }
}

#[test]
fn an_explicit_value_wins_over_a_ranged_default() {
    let mut world = World::with_seed(7);
    world
        .register_type(EntityType {
            name: "Newcomer".to_string(),
            version: 1,
            properties: vec![property(
                "ranged",
                DefaultValue::Between { low: 10, high: 20 },
            )],
        })
        .unwrap();
    let info = TransactionInfo {
        kind: "test".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    let id = tx
        .create_entity("Newcomer", &[("ranged", Value::Integer(99))])
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(world.property(id, "ranged"), Ok(Value::Integer(99)));
}
