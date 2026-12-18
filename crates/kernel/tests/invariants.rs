use std::cell::RefCell;
use std::rc::Rc;

use econlab_kernel::{
    Calendar, Change, EntityError, EntityId, EntityType, Invariant, Process, Property,
    RegistrationError, Resource, ResourceNature, Schedule, ScheduleError, Simulation, Status,
    StepError, StockFlow, Tick, TransactionError, TransactionInfo, Value, ValueType, World,
};

fn info(kind: &str, tick: u64) -> TransactionInfo {
    TransactionInfo {
        kind: kind.to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    }
}

/// A world with a Zorp type, a resource "gloop", and one Zorp committed at tick 5.
fn baseline() -> (World, EntityId) {
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Zorp".to_string(),
            version: 1,
            properties: vec![Property {
                name: "count".to_string(),
                value_type: ValueType::Integer {
                    min: None,
                    max: None,
                },
                optional: false,
                default: Value::Integer(1).into(),
                unit: None,
                mutable: true,
            }],
        })
        .unwrap();
    world
        .register_resource(Resource {
            name: "gloop".to_string(),
            unit: "gram".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        })
        .unwrap();
    let mut tx = world.begin(info("base", 5)).unwrap();
    let z = tx.create_entity("Zorp", &[]).unwrap();
    tx.add(z, "gloop", 4).unwrap();
    tx.commit().unwrap();
    (world, z)
}

fn no_gifts() -> Invariant {
    Invariant {
        name: "no_gifts".to_string(),
        check: Box::new(|_, changes| {
            if changes.iter().any(|c| matches!(c, Change::Added { .. })) {
                Err("nothing may be added for free".into())
            } else {
                Ok(())
            }
        }),
    }
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    entities: Vec<(EntityId, Status, Value, i64)>,
    flow: StockFlow,
    events: Vec<econlab_kernel::Event>,
}

fn snapshot(world: &World) -> Snapshot {
    Snapshot {
        entities: world
            .entity_ids()
            .map(|id| {
                (
                    id,
                    world.status(id).unwrap(),
                    world.property(id, "count").unwrap(),
                    world.stock(id, "gloop").unwrap(),
                )
            })
            .collect(),
        flow: world.stock_flow("gloop").unwrap(),
        events: world.events().to_vec(),
    }
}

#[test]
fn a_refused_transaction_changes_nothing_and_a_later_valid_one_commits_as_if_it_never_happened() {
    let (mut world, z) = baseline();
    let (mut control, _) = baseline();
    world.add_invariant(no_gifts()).unwrap();
    let before = snapshot(&world);

    let mut tx = world.begin(info("gift", 9)).unwrap();
    let new = tx.create_entity("Zorp", &[]).unwrap();
    tx.set_property(new, "count", Value::Integer(7)).unwrap();
    tx.add(new, "gloop", 3).unwrap();
    let error = tx.commit().unwrap_err();

    let expected = TransactionError::Invariant {
        name: "no_gifts".to_string(),
        reason: "nothing may be added for free".to_string(),
    };
    assert_eq!(error, expected);
    let text = error.to_string();
    assert!(text.contains("no_gifts"), "{text}");
    assert!(text.contains("nothing may be added for free"), "{text}");
    assert_eq!(snapshot(&world), before);

    // The refused tick 9 did not move the earliest allowed tick, and nothing was used up.
    let follow_up = |world: &mut World| {
        let mut tx = world.begin(info("next", 6)).unwrap();
        let id = tx
            .create_entity("Zorp", &[("count", Value::Integer(2))])
            .unwrap();
        tx.set_property(z, "count", Value::Integer(3)).unwrap();
        (id, tx.commit().unwrap())
    };
    assert_eq!(follow_up(&mut world), follow_up(&mut control));
    assert_eq!(snapshot(&world), snapshot(&control));
}

#[test]
fn an_empty_or_repeated_invariant_name_is_refused_and_its_check_never_runs() {
    let (mut world, z) = baseline();
    let refuse_all = |name: &str| Invariant {
        name: name.to_string(),
        check: Box::new(|_, _| Err("refuse all".into())),
    };

    assert_eq!(
        world.add_invariant(refuse_all("")),
        Err(RegistrationError::EmptyInvariantName)
    );
    world.add_invariant(no_gifts()).unwrap();
    let duplicate = RegistrationError::DuplicateInvariant("no_gifts".to_string());
    assert_eq!(
        world.add_invariant(refuse_all("no_gifts")),
        Err(duplicate.clone())
    );

    let empty_text = RegistrationError::EmptyInvariantName.to_string();
    let duplicate_text = duplicate.to_string();
    assert!(!empty_text.is_empty());
    assert!(duplicate_text.contains("no_gifts"), "{duplicate_text}");
    assert_ne!(empty_text, duplicate_text);

    // Neither refused check runs: a harmless transaction commits.
    let mut tx = world.begin(info("ok", 6)).unwrap();
    tx.set_property(z, "count", Value::Integer(2)).unwrap();
    assert!(tx.commit().is_ok());

    // The first "no_gifts" still works.
    let mut tx = world.begin(info("gift", 7)).unwrap();
    tx.add(z, "gloop", 1).unwrap();
    assert!(matches!(
        tx.commit(),
        Err(TransactionError::Invariant { name, .. }) if name == "no_gifts"
    ));
}

type Seen = Rc<RefCell<Vec<(String, Vec<Change>, Value, i64)>>>;

/// A check that records what it saw (changes, `count` and `gloop` of `z` in the world) and then gives `verdict`.
fn recorder(name: &str, z: EntityId, seen: &Seen, verdict: Option<&'static str>) -> Invariant {
    let (seen, label) = (Rc::clone(seen), name.to_string());
    Invariant {
        name: name.to_string(),
        check: Box::new(move |world, changes| {
            seen.borrow_mut().push((
                label.clone(),
                changes.to_vec(),
                world.property(z, "count").unwrap(),
                world.stock(z, "gloop").unwrap(),
            ));
            verdict.map_or(Ok(()), |reason| Err(reason.into()))
        }),
    }
}

#[test]
fn checks_see_the_changes_and_the_world_after_them_run_in_order_and_skip_refused_operations() {
    let (mut world, z) = baseline();
    let seen: Seen = Rc::default();
    world
        .add_invariant(recorder("first", z, &seen, None))
        .unwrap();
    world
        .add_invariant(recorder("second", z, &seen, Some("second says no")))
        .unwrap();
    world
        .add_invariant(recorder("third", z, &seen, Some("third says no")))
        .unwrap();

    let mut tx = world.begin(info("go", 6)).unwrap();
    tx.set_property(z, "count", Value::Integer(9)).unwrap();
    tx.add(z, "gloop", 2).unwrap();
    assert_eq!(
        tx.commit(),
        Err(TransactionError::Invariant {
            name: "second".to_string(),
            reason: "second says no".to_string(),
        })
    );

    // Registration order, stopping at the first failure: "third" never ran.
    let changes = vec![
        Change::Property {
            entity: z,
            name: "count".to_string(),
            before: Value::Integer(1),
            after: Value::Integer(9),
        },
        Change::Added {
            entity: z,
            resource: "gloop".to_string(),
            amount: 2,
        },
    ];
    let expected: Vec<_> = ["first", "second"]
        .iter()
        .map(|n| (n.to_string(), changes.clone(), Value::Integer(9), 6))
        .collect();
    assert_eq!(*seen.borrow(), expected);
    // The refusal undid it.
    assert_eq!(world.property(z, "count"), Ok(Value::Integer(1)));
    assert_eq!(world.stock(z, "gloop"), Ok(4));

    // A refused operation, and an empty transaction, give their existing errors with no check run.
    seen.borrow_mut().clear();
    let mut tx = world.begin(info("bad", 6)).unwrap();
    tx.set_property(z, "count", Value::Integer(5)).unwrap();
    assert!(tx.create_entity("Nope", &[]).is_err());
    assert_eq!(
        tx.commit(),
        Err(TransactionError::Refused(EntityError::UnknownType(
            "Nope".to_string()
        )))
    );
    let tx = world.begin(info("empty", 6)).unwrap();
    assert_eq!(tx.commit(), Err(TransactionError::NothingToCommit));
    assert!(seen.borrow().is_empty());
}

fn no_expiry(allow: bool) -> Invariant {
    Invariant {
        name: "no_expiry".to_string(),
        check: Box::new(move |_, changes| {
            let expires = changes.iter().any(|c| matches!(c, Change::Expired { .. }));
            if expires && !allow {
                Err("stock may not lapse".into())
            } else {
                Ok(())
            }
        }),
    }
}

fn lapse_error() -> TransactionError {
    TransactionError::Invariant {
        name: "no_expiry".to_string(),
        reason: "stock may not lapse".to_string(),
    }
}

/// A world with one Zorp and the non-storable resource "mist"; the Zorp holds `held` of it.
fn mist_world(held: i64, allow: bool) -> (World, EntityId) {
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Zorp".to_string(),
            version: 1,
            properties: vec![],
        })
        .unwrap();
    world
        .register_resource(Resource {
            name: "mist".to_string(),
            unit: "drop".to_string(),
            nature: ResourceNature::Consumable,
            storable: false,
            transformable: true,
            transferable: true,
            location_dependent: false,
        })
        .unwrap();
    let mut tx = world.begin(info("setup", 0)).unwrap();
    let z = tx.create_entity("Zorp", &[]).unwrap();
    if held > 0 {
        tx.add(z, "mist", held).unwrap();
    }
    tx.commit().unwrap();
    world.add_invariant(no_expiry(allow)).unwrap();
    (world, z)
}

/// A schedule whose one process adds `amount` mist at tick 1.
fn mist_schedule(z: EntityId, amount: i64) -> Schedule {
    Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: vec!["main".to_string()],
        processes: vec![Process {
            name: "make".to_string(),
            phase: "main".to_string(),
            every: "day".to_string(),
            offset: 0,
            run: Box::new(move |tick: &mut Tick<'_>| {
                if tick.number() == 1 && amount > 0 {
                    let mut tx = tick.begin("make", None, &[], &[])?;
                    tx.add(z, "mist", amount)?;
                    tx.commit()?;
                }
                Ok(())
            }),
        }],
    }
}

#[test]
fn a_check_that_refuses_expiry_stops_the_start_or_a_step_with_an_error_not_a_panic() {
    // (a) Stock held at the start: the start is refused.
    let (world, z) = mist_world(3, false);
    let error = Simulation::start(world, mist_schedule(z, 0), 1)
        .err()
        .expect("start should be refused");
    assert_eq!(error, ScheduleError::Refused(lapse_error()));
    let text = error.to_string();
    assert!(
        text.contains("no_expiry") && text.contains("stock may not lapse"),
        "{text}"
    );

    // (b) Stock made at tick 1: that step is refused, the tick does not advance, and it stays so.
    let (world, z) = mist_world(0, false);
    let mut sim = Simulation::start(world, mist_schedule(z, 2), 1).unwrap();
    let error = sim.step().unwrap_err();
    assert_eq!(
        error,
        StepError::Refused {
            tick: 1,
            error: lapse_error()
        }
    );
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.step(), Err(error.clone()));
    let text = error.to_string();
    assert!(
        text.contains("no_expiry") && text.contains("stock may not lapse"),
        "{text}"
    );

    // A check that allows expiry changes nothing: stock lapses as usual.
    let (world, z) = mist_world(3, true);
    let mut sim = Simulation::start(world, mist_schedule(z, 2), 1).unwrap();
    assert_eq!(sim.world().stock(z, "mist"), Ok(0));
    assert_eq!(sim.step(), Ok(1));
    assert_eq!(sim.world().stock(z, "mist"), Ok(0));
}
