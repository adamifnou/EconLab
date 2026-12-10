use econlab_kernel::{
    Change, EntityId, EntityType, Event, Property, Status, TransactionInfo, Value, ValueType, World,
};

fn zorp_world() -> World {
    let property = |name: &str, value_type, optional, default| Property {
        name: name.to_string(),
        value_type,
        optional,
        default,
        unit: None,
        mutable: true,
    };
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Zorp".to_string(),
            version: 1,
            properties: vec![
                property(
                    "count",
                    ValueType::Integer {
                        min: None,
                        max: None,
                    },
                    false,
                    Value::Integer(1),
                ),
                property("link", ValueType::Reference, true, Value::Null),
            ],
        })
        .unwrap();
    world
}

fn info(kind: &str, tick: u64) -> TransactionInfo {
    TransactionInfo {
        kind: kind.to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    }
}

#[test]
fn committed_transactions_keep_their_changes_and_record_one_event_each() {
    let mut world = zorp_world();

    // First transaction: create, refer to a new entity at once, read back, no-op change.
    let mut tx = world.begin(info("spawn", 5)).unwrap();
    let a = tx
        .create_entity("Zorp", &[("count", Value::Integer(3))])
        .unwrap();
    let b = tx
        .create_entity("Zorp", &[("link", Value::Reference(a))])
        .unwrap();
    assert_eq!(tx.property(b, "link"), Ok(Value::Reference(a)));
    assert_eq!(tx.created_at(a), Ok(5));
    tx.set_property(a, "count", Value::Integer(3)).unwrap();
    tx.set_property(a, "count", Value::Integer(8)).unwrap();
    assert_eq!(tx.property(a, "count"), Ok(Value::Integer(8)));
    let c = tx.create_entity("Zorp", &[]).unwrap();
    let e1 = tx.commit().unwrap();

    assert_eq!(world.property(a, "count"), Ok(Value::Integer(8)));
    assert_eq!(world.property(b, "link"), Ok(Value::Reference(a)));
    assert_eq!(world.property(c, "count"), Ok(Value::Integer(1)));
    assert_eq!(world.created_at(c), Ok(5));

    // Second transaction: status changes.
    let mut tx = world.begin(info("retire", 6)).unwrap();
    tx.set_status(a, Status::Ended).unwrap();
    tx.set_status(c, Status::Ended).unwrap();
    tx.set_status(c, Status::Archived).unwrap();
    let e2 = tx.commit().unwrap();

    // Third: same tick, names both earlier events, an ended and an archived entity.
    let third = TransactionInfo {
        kind: "settle".to_string(),
        tick: 6,
        source: Some(a),
        related: vec![c, b],
        causes: vec![e1, e2],
    };
    let mut tx = world.begin(third.clone()).unwrap();
    tx.set_property(b, "count", Value::Integer(2)).unwrap();
    let e3 = tx.commit().unwrap();

    assert!(e1 < e2 && e2 < e3);
    assert_eq!(world.property(b, "count"), Ok(Value::Integer(2)));
    assert_eq!(world.status(a), Ok(Status::Ended));
    assert_eq!(world.status(c), Ok(Status::Archived));

    let property = |entity, before: i64, after: i64| Change::Property {
        entity,
        name: "count".to_string(),
        before: Value::Integer(before),
        after: Value::Integer(after),
    };
    let status = |entity, before, after| Change::Status {
        entity,
        before,
        after,
    };
    let expected = vec![
        Event {
            id: e1,
            info: info("spawn", 5),
            changes: vec![
                Change::Created { entity: a },
                Change::Created { entity: b },
                property(a, 3, 3),
                property(a, 3, 8),
                Change::Created { entity: c },
            ],
        },
        Event {
            id: e2,
            info: info("retire", 6),
            changes: vec![
                status(a, Status::Created, Status::Ended),
                status(c, Status::Created, Status::Ended),
                status(c, Status::Ended, Status::Archived),
            ],
        },
        Event {
            id: e3,
            info: third,
            changes: vec![property(b, 1, 2)],
        },
    ];
    assert_eq!(world.events(), expected.as_slice());
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    entities: Vec<(EntityId, String, u64, Status, Vec<Value>)>,
    events: Vec<Event>,
}

/// Everything observable: each entity's type, creation tick, status and every property, plus events.
fn snapshot(world: &World) -> Snapshot {
    let entities = world
        .entity_ids()
        .map(|id| {
            let type_name = world.type_name(id).unwrap();
            let values = world
                .entity_type(type_name)
                .unwrap()
                .properties
                .iter()
                .map(|p| world.property(id, &p.name).unwrap())
                .collect();
            (
                id,
                type_name.to_string(),
                world.created_at(id).unwrap(),
                world.status(id).unwrap(),
                values,
            )
        })
        .collect();
    Snapshot {
        entities,
        events: world.events().to_vec(),
    }
}

/// A world with a baseline commit at tick 5: two Wide entities and one Narrow.
fn baseline() -> (World, [EntityId; 3]) {
    let field = |name: &str, value_type, optional, default| Property {
        name: name.to_string(),
        value_type,
        optional,
        default,
        unit: None,
        mutable: true,
    };
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Wide".to_string(),
            version: 1,
            properties: vec![
                field("flag", ValueType::Boolean, false, Value::Boolean(false)),
                field(
                    "n",
                    ValueType::Integer {
                        min: None,
                        max: None,
                    },
                    false,
                    Value::Integer(1),
                ),
                field(
                    "r",
                    ValueType::Float {
                        min: None,
                        max: None,
                    },
                    false,
                    Value::Float(0.5),
                ),
                field("s", ValueType::String, true, Value::Null),
                field(
                    "e",
                    ValueType::Enumeration {
                        allowed: vec!["red".to_string(), "teal".to_string()],
                    },
                    false,
                    Value::Enumeration("red".to_string()),
                ),
                field("link", ValueType::Reference, true, Value::Null),
            ],
        })
        .unwrap();
    world
        .register_type(EntityType {
            name: "Narrow".to_string(),
            version: 1,
            properties: vec![field(
                "count",
                ValueType::Integer {
                    min: None,
                    max: None,
                },
                false,
                Value::Integer(7),
            )],
        })
        .unwrap();

    let mut tx = world.begin(info("base", 5)).unwrap();
    let w1 = tx
        .create_entity(
            "Wide",
            &[
                ("flag", Value::Boolean(true)),
                ("n", Value::Integer(4)),
                ("r", Value::Float(2.5)),
                ("s", Value::String("hi".to_string())),
                ("e", Value::Enumeration("teal".to_string())),
            ],
        )
        .unwrap();
    let w2 = tx.create_entity("Wide", &[]).unwrap();
    let n1 = tx.create_entity("Narrow", &[]).unwrap();
    tx.commit().unwrap();
    (world, [w1, w2, n1])
}

#[test]
fn a_dropped_transaction_undoes_everything_and_uses_up_no_identifier() {
    let (mut world, [w1, w2, n1]) = baseline();
    let (mut control, control_ids) = baseline();
    assert_eq!([w1, w2, n1], control_ids);
    let before = snapshot(&world);

    let mut tx = world.begin(info("doomed", 9)).unwrap();
    // Every value type changes; value to null and null to value.
    tx.set_property(w1, "flag", Value::Boolean(false)).unwrap();
    tx.set_property(w1, "r", Value::Float(-1.5)).unwrap();
    tx.set_property(w1, "s", Value::Null).unwrap();
    tx.set_property(w1, "e", Value::Enumeration("red".to_string()))
        .unwrap();
    tx.set_property(w1, "link", Value::Reference(w2)).unwrap();
    tx.set_property(w2, "s", Value::String("now".to_string()))
        .unwrap();
    tx.set_property(w2, "link", Value::Reference(w1)).unwrap();
    tx.set_property(w2, "link", Value::Null).unwrap();
    // One property several times.
    for n in [10, 11, 12, 4] {
        tx.set_property(w1, "n", Value::Integer(n)).unwrap();
    }
    // Several status steps on one entity, and one on another.
    for status in [
        Status::Active,
        Status::Inactive,
        Status::Active,
        Status::Ended,
        Status::Archived,
    ] {
        tx.set_status(w1, status).unwrap();
    }
    tx.set_status(n1, Status::Active).unwrap();
    // Interleaved creations of two types, altered and archived within the transaction.
    let x = tx
        .create_entity("Wide", &[("n", Value::Integer(50))])
        .unwrap();
    let y = tx
        .create_entity("Narrow", &[("count", Value::Integer(99))])
        .unwrap();
    let z = tx
        .create_entity("Wide", &[("link", Value::Reference(x))])
        .unwrap();
    tx.set_property(y, "count", Value::Integer(100)).unwrap();
    tx.set_property(z, "s", Value::String("zz".to_string()))
        .unwrap();
    for status in [Status::Active, Status::Ended, Status::Archived] {
        tx.set_status(z, status).unwrap();
    }
    assert_eq!(tx.property(w1, "n"), Ok(Value::Integer(4)));
    assert_eq!(tx.status(z), Ok(Status::Archived));
    drop(tx);

    assert_eq!(snapshot(&world), before);

    // Nothing was used up: the same follow-up transaction matches a world that never began one.
    let follow_up = |world: &mut World| {
        let mut tx = world.begin(info("next", 10)).unwrap();
        let ids = [
            tx.create_entity("Wide", &[]).unwrap(),
            tx.create_entity("Narrow", &[]).unwrap(),
            tx.create_entity("Wide", &[("n", Value::Integer(2))])
                .unwrap(),
        ];
        let event = tx.commit().unwrap();
        (ids, event)
    };
    assert_eq!(follow_up(&mut world), follow_up(&mut control));
    assert_eq!(snapshot(&world), snapshot(&control));
}
