use econlab_kernel::{
    Change, EntityType, Event, Property, Status, TransactionInfo, Value, ValueType, World,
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
