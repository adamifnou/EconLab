use econlab_kernel::{
    Change, EntityError, EntityId, EntityType, Event, Property, Status, Transaction,
    TransactionError, TransactionInfo, Value, ValueError, ValueType, World,
};

fn zorp_world() -> World {
    let property = |name: &str, value_type, optional, default: Value| Property {
        name: name.to_string(),
        value_type,
        optional,
        default: default.into(),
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
    let field = |name: &str, value_type, optional, default: Value| Property {
        name: name.to_string(),
        value_type,
        optional,
        default: default.into(),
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
        .create_entity(
            "Wide",
            &[
                ("flag", Value::Boolean(true)),
                ("n", Value::Integer(50)),
                ("r", Value::Float(9.5)),
                ("s", Value::String("xs".to_string())),
                ("e", Value::Enumeration("teal".to_string())),
                ("link", Value::Reference(w2)),
            ],
        )
        .unwrap();
    let y = tx
        .create_entity("Narrow", &[("count", Value::Integer(99))])
        .unwrap();
    let z = tx
        .create_entity(
            "Wide",
            &[
                ("flag", Value::Boolean(true)),
                ("n", Value::Integer(51)),
                ("r", Value::Float(-3.25)),
                ("s", Value::String("zs".to_string())),
                ("e", Value::Enumeration("teal".to_string())),
                ("link", Value::Reference(x)),
            ],
        )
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

/// A world with a baseline commit at tick 5: purses `a` (50) and `b` (95), balances limited to 0..=100.
fn purse_baseline() -> (World, [EntityId; 2]) {
    let mut world = purse_world();
    let mut tx = world.begin(info("base", 5)).unwrap();
    let a = tx
        .create_entity("Purse", &[("balance", Value::Integer(50))])
        .unwrap();
    let b = tx
        .create_entity("Purse", &[("balance", Value::Integer(95))])
        .unwrap();
    tx.commit().unwrap();
    (world, [a, b])
}

/// A world with the Purse type registered and nothing else.
fn purse_world() -> World {
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Purse".to_string(),
            version: 1,
            properties: vec![Property {
                name: "balance".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(100),
                },
                optional: false,
                default: Value::Integer(10).into(),
                unit: None,
                mutable: true,
            }],
        })
        .unwrap();
    world
}

fn too_much() -> EntityError {
    EntityError::InvalidValue {
        property: "balance".to_string(),
        reason: ValueError::OutOfRange,
    }
}

/// A fresh valid transaction commits normally, with the ids and event a never-disturbed world gives.
fn assert_next_commit_matches_control(world: &mut World, control: &mut World) {
    let follow_up = |world: &mut World| {
        let mut tx = world.begin(info("next", 6)).unwrap();
        let ids = [
            tx.create_entity("Purse", &[]).unwrap(),
            tx.create_entity("Purse", &[("balance", Value::Integer(1))])
                .unwrap(),
        ];
        (ids, tx.commit().unwrap())
    };
    assert_eq!(follow_up(world), follow_up(control));
    assert_eq!(snapshot(world), snapshot(control));
}

#[test]
fn a_refused_transfer_cannot_commit_even_if_the_refusal_is_ignored() {
    let (mut world, [a, b]) = purse_baseline();
    let (mut control, _) = purse_baseline();
    let before = snapshot(&world);

    let mut tx = world.begin(info("transfer", 6)).unwrap();
    assert_eq!(tx.set_property(a, "balance", Value::Integer(40)), Ok(()));
    assert_eq!(
        tx.set_property(b, "balance", Value::Integer(105)),
        Err(too_much())
    );
    assert_eq!(tx.commit(), Err(TransactionError::Refused(too_much())));

    assert_eq!(world.property(a, "balance"), Ok(Value::Integer(50)));
    assert_eq!(world.property(b, "balance"), Ok(Value::Integer(95)));
    assert_eq!(snapshot(&world), before);
    assert_next_commit_matches_control(&mut world, &mut control);
}

/// Runs `body` in a transaction at tick 6; it returns the first refusal it caused.
/// The commit must then return exactly that refusal and change nothing.
fn assert_first_refusal_wins(
    body: impl FnOnce(&mut Transaction<'_>, [EntityId; 2]) -> EntityError,
) {
    let (mut world, ids) = purse_baseline();
    let (mut control, _) = purse_baseline();
    let before = snapshot(&world);

    let mut tx = world.begin(info("mixed", 6)).unwrap();
    let first = body(&mut tx, ids);
    assert_eq!(tx.commit(), Err(TransactionError::Refused(first)));

    assert_eq!(snapshot(&world), before);
    assert_next_commit_matches_control(&mut world, &mut control);
}

#[test]
fn the_first_refusal_is_returned_whatever_the_operation_and_whatever_follows() {
    let unknown_type = || EntityError::UnknownType("Nope".to_string());
    let bad_step = || EntityError::InvalidTransition {
        from: Status::Created,
        to: Status::Archived,
    };
    let fine = |tx: &mut Transaction<'_>, a| {
        assert_eq!(tx.set_property(a, "balance", Value::Integer(1)), Ok(()));
    };

    // The first refusal is a creation.
    assert_first_refusal_wins(|tx, [a, b]| {
        fine(tx, a);
        assert_eq!(tx.create_entity("Nope", &[]), Err(unknown_type()));
        fine(tx, a);
        assert_eq!(
            tx.set_property(b, "balance", Value::Integer(105)),
            Err(too_much())
        );
        assert!(tx.create_entity("Purse", &[]).is_ok());
        unknown_type()
    });

    // The first refusal is a property change.
    assert_first_refusal_wins(|tx, [a, b]| {
        fine(tx, a);
        assert_eq!(
            tx.set_property(b, "balance", Value::Integer(105)),
            Err(too_much())
        );
        assert!(tx.create_entity("Purse", &[]).is_ok());
        assert_eq!(tx.set_status(a, Status::Archived), Err(bad_step()));
        assert_eq!(tx.create_entity("Nope", &[]), Err(unknown_type()));
        too_much()
    });

    // The first refusal is a status change.
    assert_first_refusal_wins(|tx, [a, b]| {
        fine(tx, a);
        assert_eq!(tx.set_status(b, Status::Archived), Err(bad_step()));
        assert_eq!(tx.set_status(a, Status::Active), Ok(()));
        assert_eq!(tx.create_entity("Nope", &[]), Err(unknown_type()));
        assert_eq!(
            tx.set_property(b, "balance", Value::Integer(105)),
            Err(too_much())
        );
        bad_step()
    });

    // A refused operation alone is Refused, not NothingToCommit.
    assert_first_refusal_wins(|tx, [_, b]| {
        assert_eq!(
            tx.set_property(b, "balance", Value::Integer(105)),
            Err(too_much())
        );
        too_much()
    });
    assert_first_refusal_wins(|tx, _| {
        assert_eq!(tx.create_entity("Nope", &[]), Err(unknown_type()));
        unknown_type()
    });
}

fn begin_err(world: &mut World, info: TransactionInfo) -> TransactionError {
    match world.begin(info) {
        Err(error) => error,
        Ok(_) => panic!("begin should have been refused"),
    }
}

#[test]
fn bad_beginnings_are_refused_and_change_nothing() {
    let (mut world, [a, b]) = purse_baseline();
    let (mut control, _) = purse_baseline();
    let real_event = world.events()[0].id;

    // An entity id from a bigger world, an event id from a world with more events,
    // and an entity id from a transaction that was rolled back.
    let (mut other, _) = purse_baseline();
    let mut tx = other.begin(info("more", 6)).unwrap();
    let foreign_entity = (0..5)
        .map(|_| tx.create_entity("Purse", &[]).unwrap())
        .last()
        .unwrap();
    tx.commit().unwrap();
    // The id this world would issue to its next event, taken from the other world.
    let next_event = other.events()[1].id;
    let mut foreign_event = real_event;
    for tick in 7..10 {
        let mut tx = other.begin(info("more", tick)).unwrap();
        tx.set_property(a, "balance", Value::Integer(tick as i64))
            .unwrap();
        foreign_event = tx.commit().unwrap();
    }
    let mut tx = world.begin(info("doomed", 6)).unwrap();
    let rolled_back = tx.create_entity("Purse", &[]).unwrap();
    drop(tx);

    let before = snapshot(&world);
    let with = |source, related: Vec<EntityId>, causes: Vec<_>| TransactionInfo {
        kind: "k".to_string(),
        tick: 6,
        source,
        related,
        causes,
    };
    let cases = [
        (info("", 6), TransactionError::EmptyKind),
        (
            info("k", 4),
            TransactionError::TickInPast { last: 5, given: 4 },
        ),
        (
            with(Some(foreign_entity), vec![], vec![]),
            TransactionError::UnknownEntity(foreign_entity),
        ),
        (
            with(Some(rolled_back), vec![], vec![]),
            TransactionError::UnknownEntity(rolled_back),
        ),
        (
            with(None, vec![foreign_entity], vec![]),
            TransactionError::UnknownEntity(foreign_entity),
        ),
        (
            with(Some(a), vec![a, b, rolled_back], vec![]),
            TransactionError::UnknownEntity(rolled_back),
        ),
        (
            with(None, vec![], vec![next_event]),
            TransactionError::UnknownCause(next_event),
        ),
        (
            with(None, vec![], vec![foreign_event]),
            TransactionError::UnknownCause(foreign_event),
        ),
        (
            with(Some(a), vec![b], vec![real_event, foreign_event]),
            TransactionError::UnknownCause(foreign_event),
        ),
    ];
    for (i, (bad, expected)) in cases.into_iter().enumerate() {
        assert_eq!(begin_err(&mut world, bad), expected, "case {i}");
        assert_eq!(snapshot(&world), before, "case {i}");
    }
    assert_next_commit_matches_control(&mut world, &mut control);
}

/// The earliest allowed tick is still 5: tick 4 is refused and tick 5 is accepted.
fn assert_last_tick_is_still_5(world: &mut World) {
    assert_eq!(
        begin_err(world, info("k", 4)),
        TransactionError::TickInPast { last: 5, given: 4 }
    );
    assert!(world.begin(info("k", 5)).is_ok());
}

#[test]
fn only_a_commit_moves_the_earliest_allowed_tick_and_empty_commits_are_refused() {
    // A fresh world accepts any tick, including 0.
    for tick in [0, 1, 1_000_000] {
        let mut world = purse_world();
        let mut tx = world.begin(info("k", tick)).unwrap();
        tx.create_entity("Purse", &[]).unwrap();
        tx.commit().unwrap();
    }
    for tick in [0, 1_000_000] {
        assert!(purse_world().begin(info("k", tick)).is_ok());
    }

    // An equal tick is allowed after a commit.
    let (mut world, [_, b]) = purse_baseline();
    let (mut control, _) = purse_baseline();
    assert_last_tick_is_still_5(&mut world);

    // A dropped transaction at a much later tick leaves the earliest tick alone.
    let tx = world.begin(info("k", 100)).unwrap();
    drop(tx);
    assert_last_tick_is_still_5(&mut world);

    // So does one whose commit was refused.
    let mut tx = world.begin(info("k", 100)).unwrap();
    assert_eq!(
        tx.set_property(b, "balance", Value::Integer(105)),
        Err(too_much())
    );
    assert_eq!(tx.commit(), Err(TransactionError::Refused(too_much())));
    assert_last_tick_is_still_5(&mut world);

    // And one with no changes: refused, nothing changes, tick unmoved.
    let before = snapshot(&world);
    let tx = world.begin(info("k", 100)).unwrap();
    assert_eq!(tx.commit(), Err(TransactionError::NothingToCommit));
    assert_eq!(snapshot(&world), before);
    assert_last_tick_is_still_5(&mut world);

    assert_next_commit_matches_control(&mut world, &mut control);
}

fn commit_balance(
    world: &mut World,
    tick: u64,
    id: EntityId,
    balance: i64,
) -> econlab_kernel::EventId {
    commit_with_causes(world, tick, id, balance, vec![])
}

fn commit_with_causes(
    world: &mut World,
    tick: u64,
    id: EntityId,
    balance: i64,
    causes: Vec<econlab_kernel::EventId>,
) -> econlab_kernel::EventId {
    let mut tx = world
        .begin(TransactionInfo {
            causes,
            ..info("set", tick)
        })
        .unwrap();
    tx.set_property(id, "balance", Value::Integer(balance))
        .unwrap();
    tx.commit().unwrap()
}

#[test]
fn taking_events_empties_the_log_but_changes_nothing_else() {
    assert_eq!(purse_world().take_events(), vec![]);

    let (mut world, [a, b]) = purse_baseline();
    let (mut control, _) = purse_baseline();
    let e0 = world.events()[0].id;
    for w in [&mut world, &mut control] {
        commit_balance(w, 6, a, 1);
        commit_balance(w, 7, a, 2);
    }
    let recorded = world.events().to_vec();
    assert_eq!(recorded.len(), 3);

    let taken = world.take_events();
    assert_eq!(taken, recorded);
    assert!(world.events().is_empty());
    assert_eq!(world.take_events(), vec![]);

    // Entity state is untouched, and so is the earliest allowed tick.
    assert_eq!(snapshot(&world).entities, snapshot(&control).entities);
    assert_eq!(
        begin_err(&mut world, info("k", 6)),
        TransactionError::TickInPast { last: 7, given: 6 }
    );
    assert!(world.begin(info("k", 7)).is_ok());

    // A taken event can still be a cause; identifiers continue as if nothing was taken.
    let mut all_taken = taken;
    let e3 = commit_with_causes(&mut world, 8, b, 96, vec![e0]);
    assert_eq!(commit_with_causes(&mut control, 8, b, 96, vec![e0]), e3);
    assert_eq!(world.events(), &control.events()[3..]);
    assert_eq!(world.events()[0].info.causes, vec![e0]);

    // Taking again, with commits in between, still continues the identifiers.
    all_taken.extend(world.take_events());
    for tick in [9, 10] {
        let id = commit_balance(&mut world, tick, a, tick as i64);
        assert_eq!(commit_balance(&mut control, tick, a, tick as i64), id);
        all_taken.extend(world.take_events());
        assert!(world.events().is_empty());
    }
    let id = commit_balance(&mut world, 11, a, 3);
    assert_eq!(commit_balance(&mut control, 11, a, 3), id);
    all_taken.extend(world.events().iter().cloned());
    assert_eq!(all_taken, control.events());
    assert_eq!(snapshot(&world).entities, snapshot(&control).entities);

    // An id that was never committed here is still unknown.
    let (mut other, _) = purse_baseline();
    let mut never = e0;
    for tick in 6..26 {
        never = commit_balance(&mut other, tick, a, 1);
    }
    assert_eq!(
        begin_err(
            &mut world,
            TransactionInfo {
                causes: vec![never],
                ..info("k", 11)
            }
        ),
        TransactionError::UnknownCause(never)
    );
}

fn message(error: &dyn std::error::Error) -> String {
    error.to_string()
}

#[test]
fn transaction_errors_are_std_errors_with_distinct_messages_that_say_why() {
    let (world, [a, _]) = purse_baseline();
    let event = world.events()[0].id;

    let refusals = [too_much(), EntityError::UnknownType("Nope".to_string())];
    let mut errors = vec![
        TransactionError::EmptyKind,
        TransactionError::TickInPast {
            last: 1717,
            given: 2323,
        },
        TransactionError::UnknownEntity(a),
        TransactionError::UnknownCause(event),
        TransactionError::NothingToCommit,
    ];
    errors.extend(refusals.iter().cloned().map(TransactionError::Refused));

    let mut messages: Vec<String> = errors.iter().map(|e| message(e)).collect();
    assert!(messages.iter().all(|m| !m.is_empty()), "{messages:?}");

    // The numbers behind a tick refusal are named.
    assert!(messages[1].contains("1717") && messages[1].contains("2323"));
    // A refusal says what the inner refusal says.
    for (error, inner) in errors[5..].iter().zip(&refusals) {
        let text = message(error);
        assert!(text.contains(&inner.to_string()), "{error:?}: {text}");
    }

    messages.sort();
    messages.dedup();
    assert_eq!(
        messages.len(),
        errors.len(),
        "duplicate messages: {messages:?}"
    );
}

/// Runs a long mixed sequence on a fresh world; returns every result, then the final state.
fn run_sequence() -> Vec<String> {
    let mut log = Vec::new();
    let (mut world, [w1, w2, n1]) = baseline();
    let e0 = world.events()[0].id;
    let text = |s: &str| Value::String(s.to_string());

    // A commit using all three change kinds, a source, related entities and a cause.
    let mut tx = world
        .begin(TransactionInfo {
            kind: "mix".to_string(),
            tick: 6,
            source: Some(w1),
            related: vec![w2, n1],
            causes: vec![e0],
        })
        .unwrap();
    let x = tx
        .create_entity("Wide", &[("r", Value::Float(1e-300)), ("s", text("héllo"))])
        .unwrap();
    log.push(format!(
        "{:?}",
        tx.set_property(w1, "r", Value::Float(-0.0))
    ));
    log.push(format!("{:?}", tx.set_property(w1, "s", text(""))));
    log.push(format!(
        "{:?}",
        tx.set_property(w2, "link", Value::Reference(x))
    ));
    log.push(format!("{:?}", tx.set_status(w2, Status::Active)));
    log.push(format!("{:?}", tx.commit()));

    // A dropped transaction.
    let mut tx = world.begin(info("dropped", 7)).unwrap();
    log.push(format!("{:?}", tx.create_entity("Narrow", &[])));
    log.push(format!("{:?}", tx.set_status(w1, Status::Ended)));
    drop(tx);

    // A refused operation, the commit refused, and a good operation first.
    let mut tx = world.begin(info("refused", 8)).unwrap();
    log.push(format!("{:?}", tx.set_property(w2, "n", Value::Integer(5))));
    log.push(format!(
        "{:?}",
        tx.set_property(w2, "n", Value::Boolean(true))
    ));
    log.push(format!("{:?}", tx.set_status(n1, Status::Archived)));
    log.push(format!("{:?}", tx.commit()));

    // Refused beginnings and an empty commit.
    log.push(format!("{:?}", begin_err(&mut world, info("", 8))));
    log.push(format!("{:?}", begin_err(&mut world, info("late", 2))));
    let tx = world.begin(info("empty", 9)).unwrap();
    log.push(format!("{:?}", tx.commit()));

    // Take the events, then name a taken one as a cause.
    log.push(format!("{:?}", world.take_events()));
    let mut tx = world
        .begin(TransactionInfo {
            causes: vec![e0],
            related: vec![x],
            ..info("after", 10)
        })
        .unwrap();
    log.push(format!(
        "{:?}",
        tx.set_property(x, "n", Value::Integer(i64::MIN))
    ));
    log.push(format!(
        "{:?}",
        tx.set_property(x, "r", Value::Float(0.1 + 0.2))
    ));
    log.push(format!(
        "{:?}",
        tx.set_property(x, "flag", Value::Boolean(true))
    ));
    log.push(format!("{:?}", tx.commit()));

    log.push(format!("{:?}", snapshot(&world)));
    log
}

#[test]
fn the_same_transactions_on_two_fresh_worlds_give_identical_results_state_and_events() {
    let first = run_sequence();
    let second = run_sequence();
    assert_eq!(first, second);
    assert!(first.iter().any(|line| line.starts_with("Ok(")));
    assert!(first.iter().any(|line| line.contains("Refused")));
}

fn living_both(world: &World) -> (Vec<EntityId>, Vec<EntityId>) {
    (
        world.living("Zorp").collect(),
        world.living("Other").collect(),
    )
}

#[test]
fn a_failed_or_dropped_transaction_leaves_the_living_as_it_was() {
    let mut world = zorp_world();
    world
        .register_type(EntityType {
            name: "Other".to_string(),
            version: 1,
            properties: vec![],
        })
        .unwrap();
    let mut tx = world.begin(info("setup", 1)).unwrap();
    let z1 = tx.create_entity("Zorp", &[]).unwrap();
    let z2 = tx.create_entity("Zorp", &[]).unwrap();
    let o1 = tx.create_entity("Other", &[]).unwrap();
    tx.set_status(z2, Status::Ended).unwrap();
    tx.commit().unwrap();
    let before = living_both(&world);
    assert_eq!(before, (vec![z1], vec![o1]));

    // Dropped uncommitted: one created, one ended, one ended entity archived.
    let mut tx = world.begin(info("dropped", 2)).unwrap();
    let zc = tx.create_entity("Zorp", &[]).unwrap();
    let oc = tx.create_entity("Other", &[]).unwrap();
    tx.set_status(z1, Status::Ended).unwrap();
    tx.set_status(z2, Status::Archived).unwrap();
    tx.set_status(o1, Status::Ended).unwrap();
    // Inside the transaction the changes show at once.
    assert_eq!(tx.living("Zorp").collect::<Vec<_>>(), vec![zc]);
    assert_eq!(tx.living("Other").collect::<Vec<_>>(), vec![oc]);
    drop(tx);
    assert_eq!(living_both(&world), before);

    // Failed: the same, then a refused step poisons the commit.
    let mut tx = world.begin(info("failed", 2)).unwrap();
    let zc = tx.create_entity("Zorp", &[]).unwrap();
    tx.set_status(z1, Status::Ended).unwrap();
    tx.set_status(z2, Status::Archived).unwrap();
    assert!(tx.set_status(z2, Status::Active).is_err());
    assert_eq!(tx.living("Zorp").collect::<Vec<_>>(), vec![zc]);
    assert_eq!(tx.living("Other").collect::<Vec<_>>(), vec![o1]);
    assert!(tx.commit().is_err());
    assert_eq!(living_both(&world), before);

    // The world still works: a later commit is reflected.
    let mut tx = world.begin(info("later", 2)).unwrap();
    let z3 = tx.create_entity("Zorp", &[]).unwrap();
    tx.set_status(z1, Status::Ended).unwrap();
    tx.commit().unwrap();
    assert_eq!(living_both(&world), (vec![z3], vec![o1]));
}
