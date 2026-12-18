use econlab_kernel::{
    Calendar, Change, EntityId, EntityType, Invariant, Period, Process, Property, Resource,
    ResourceNature, Schedule, Simulation, Status, Tick, TransactionInfo, Value, ValueType, World,
};

type Run = Box<dyn Fn(&mut Tick<'_>) -> Result<(), Box<dyn std::error::Error>>>;

const PROPS: [&str; 7] = ["n", "f", "s", "r", "mood", "ok", "m"];
const RESOURCES: [&str; 2] = ["gloop", "wibble"];

fn prop(name: &str, value_type: ValueType) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

fn process(name: &str, phase: &str, every: &str, run: Run) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: every.to_string(),
        offset: 0,
        run,
    }
}

/// The same small world every time: five things made at day 0, then processes that change them.
fn build() -> Simulation {
    let mut world = World::new();
    world
        .register_type(EntityType {
            name: "Thing".to_string(),
            version: 1,
            properties: vec![
                prop(
                    "n",
                    ValueType::Integer {
                        min: None,
                        max: None,
                    },
                ),
                prop(
                    "f",
                    ValueType::Float {
                        min: None,
                        max: None,
                    },
                ),
                prop("s", ValueType::String),
                prop("r", ValueType::Reference),
                prop(
                    "mood",
                    ValueType::Enumeration {
                        allowed: vec!["red".to_string(), "blue".to_string()],
                    },
                ),
                prop("ok", ValueType::Boolean),
                prop(
                    "m",
                    ValueType::Integer {
                        min: None,
                        max: None,
                    },
                ),
            ],
        })
        .unwrap();
    for (name, storable) in [("gloop", true), ("wibble", false)] {
        world
            .register_resource(Resource {
                name: name.to_string(),
                unit: "gram".to_string(),
                nature: ResourceNature::Consumable,
                storable,
                transformable: true,
                transferable: true,
                location_dependent: false,
            })
            .unwrap();
    }
    let mut tx = world
        .begin(TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    for _ in 0..5 {
        tx.create_entity("Thing", &[]).unwrap();
    }
    tx.commit().unwrap();
    let ids: Vec<EntityId> = world.entity_ids().collect();
    let (a, b, c, d, e) = (ids[0], ids[1], ids[2], ids[3], ids[4]);

    let life: Run = Box::new(move |tick| {
        let t = tick.number();
        let spawned = tick.entity_ids().nth(5);
        let mut tx = tick.begin("life", None, &[], &[])?;
        match t {
            1 => {
                for x in [a, b, c, d] {
                    tx.set_status(x, Status::Active)?;
                }
            }
            2 => tx.set_status(c, Status::Inactive)?,
            3 => {
                tx.set_property(a, "n", Value::Integer(i64::MAX))?;
                tx.set_property(b, "n", Value::Integer(i64::MIN))?;
                tx.set_property(a, "f", Value::Float(-0.0))?;
                tx.set_property(b, "f", Value::Float(0.1 + 0.2))?;
                tx.set_property(c, "s", Value::String("q\"uo\nte \u{1F980}".to_string()))?;
                tx.set_property(a, "s", Value::String(String::new()))?;
                tx.set_property(d, "mood", Value::Enumeration("red".to_string()))?;
                tx.set_property(b, "ok", Value::Boolean(true))?;
                tx.set_property(d, "n", Value::Integer(5))?;
            }
            4 => {
                tx.set_property(d, "n", Value::Null)?;
                tx.create_entity("Thing", &[("n", Value::Integer(4))])?;
            }
            5 => tx.set_property(a, "r", Value::Reference(d))?,
            6 => tx.set_status(d, Status::Ended)?,
            7 => tx.set_status(b, Status::Ended)?,
            8 => tx.set_status(b, Status::Archived)?,
            9 => {
                tx.set_status(spawned.unwrap(), Status::Active)?;
            }
            12 => tx.set_status(e, Status::Active)?,
            20 => tx.set_property(a, "s", Value::String("later".to_string()))?,
            _ => return Ok(()),
        }
        tx.commit()?;
        Ok(())
    });
    let econ: Run = Box::new(move |tick| {
        let t = tick.number();
        let amount = tick.random("c").between(1, 5)?;
        let mut tx = tick.begin("econ", None, &[], &[])?;
        if t == 1 {
            tx.add(b, "gloop", 4)?;
            tx.add(d, "gloop", 2)?;
            tx.add(a, "gloop", 10)?;
        }
        if t == 5 {
            tx.remove(d, "gloop", 2)?;
        }
        if t == 6 {
            tx.remove(b, "gloop", 4)?;
        }
        tx.add(a, "gloop", 2)?;
        tx.transfer(a, c, "gloop", 1)?;
        if t % 2 == 0 {
            tx.remove(a, "gloop", 1)?;
        }
        tx.add(c, "gloop", amount)?;
        tx.add(a, "wibble", 2)?;
        tx.commit()?;
        Ok(())
    });
    let check: Run = Box::new(move |tick| {
        assert_eq!(tick.stock(a, "wibble"), Ok(2));
        Ok(())
    });
    let weekly: Run = Box::new(move |tick| {
        let t = tick.number() as i64;
        let mut tx = tick.begin("weekly", None, &[], &[])?;
        tx.create_entity("Thing", &[("m", Value::Integer(t))])?;
        tx.commit()?;
        Ok(())
    });
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![Period {
                name: "week".to_string(),
                ticks: 7,
            }],
        },
        phases: ["alpha", "beta", "gamma"].map(String::from).to_vec(),
        processes: vec![
            process("life", "alpha", "day", life),
            process("econ", "beta", "day", econ),
            process("check", "gamma", "day", check),
            process("weekly", "gamma", "week", weekly),
        ],
    };
    Simulation::start(world, schedule, 42).unwrap()
}

fn show(v: &Value) -> String {
    match v {
        Value::Float(f) => format!("Float({:016x})", f.to_bits()),
        other => format!("{other:?}"),
    }
}

/// Everything observable about a simulation, floats by their bits.
fn observe(sim: &Simulation) -> Vec<String> {
    let w = sim.world();
    let mut out = vec![
        format!("tick {}", sim.tick()),
        format!("{:?}", w.check_stocks()),
    ];
    for e in w.entity_ids() {
        let props: Vec<String> = PROPS
            .iter()
            .map(|p| show(&w.property(e, p).unwrap()))
            .collect();
        let stocks: Vec<String> = RESOURCES
            .iter()
            .map(|r| format!("{:?}", w.stock(e, r)))
            .collect();
        out.push(format!(
            "{e:?} {} {} {:?} {props:?} {stocks:?}",
            w.type_name(e).unwrap(),
            w.created_at(e).unwrap(),
            w.status(e).unwrap(),
        ));
    }
    for r in RESOURCES {
        out.push(format!("{r} {:?}", w.stock_flow(r)));
    }
    out
}

fn same_day(day: u64, a: &mut Simulation, others: &mut [&mut Simulation]) {
    assert_eq!(a.step(), Ok(day));
    let (state, events) = (observe(a), format!("{:?}", a.take_events()));
    for b in others {
        assert_eq!(b.step(), Ok(day));
        assert_eq!(observe(b), state, "state on day {day}");
        assert_eq!(
            format!("{:?}", b.take_events()),
            events,
            "events on day {day}"
        );
    }
}

#[test]
fn a_restored_simulation_carries_on_exactly_like_the_uninterrupted_one() {
    let mut a = build();
    for day in 1..=10 {
        assert_eq!(a.step(), Ok(day));
    }
    // The run really did all the things the snapshot must carry.
    let w = a.world();
    let ids: Vec<EntityId> = w.entity_ids().collect();
    let statuses: Vec<Status> = ids.iter().map(|e| w.status(*e).unwrap()).collect();
    assert_eq!(statuses[3], Status::Ended);
    assert_eq!(statuses[1], Status::Archived);
    assert_eq!(statuses[2], Status::Inactive);
    assert_eq!(statuses[4], Status::Created);
    assert_eq!(w.property(ids[0], "r"), Ok(Value::Reference(ids[3])));

    let snapshot = a.snapshot().unwrap();
    let untaken = a.take_events();
    assert!(!untaken.is_empty());

    let mut b = build();
    b.restore(&snapshot).unwrap();
    assert_eq!(b.tick(), 10);
    assert!(b.take_events().is_empty());
    assert_eq!(observe(&b), observe(&a));

    // A snapshot of B straight after restoring behaves like the original.
    let again = b.snapshot().unwrap();
    let mut c = build();
    c.restore(&again).unwrap();
    assert_eq!(c.tick(), 10);
    assert!(c.take_events().is_empty());

    for day in 11..=30 {
        same_day(day, &mut a, &mut [&mut b, &mut c]);
    }
    assert_eq!(
        a.world().entity_ids().count(),
        5 + 1 + 4,
        "weekly spawns on 7, 14, 21, 28"
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Fail {
    /// A process returns an error.
    Process,
    /// A process's transaction is refused (removing stock it does not have).
    Refusal,
    /// Closing the tick: the expiry of non-storable stock is refused.
    Expiry,
}

#[derive(Clone)]
struct Opts {
    extra_type: bool,
    extra_resource: bool,
    drop_resource: bool,
    max: i64,
    scale: i64,
    fail: Option<(u64, Fail)>,
}

fn opts() -> Opts {
    Opts {
        extra_type: false,
        extra_resource: false,
        drop_resource: false,
        max: 10,
        scale: 1,
        fail: None,
    }
}

/// Two Zorps; each day the first gains gloop and `n = day * scale`.
fn mini(o: Opts) -> Simulation {
    let mut world = World::new();
    let n = Property {
        optional: false,
        default: Value::Integer(0).into(),
        ..prop(
            "n",
            ValueType::Integer {
                min: Some(0),
                max: Some(o.max),
            },
        )
    };
    let zorp = EntityType {
        name: "Zorp".to_string(),
        version: 1,
        properties: vec![n],
    };
    world.register_type(zorp).unwrap();
    if o.extra_type {
        let extra = EntityType {
            name: "Extra".to_string(),
            version: 1,
            properties: vec![],
        };
        world.register_type(extra).unwrap();
    }
    let mut names = vec![("gloop", true)];
    if !o.drop_resource {
        names.push(("wibble", false));
    }
    if o.extra_resource {
        names.push(("bloop", true));
    }
    for (name, storable) in names {
        world
            .register_resource(Resource {
                name: name.to_string(),
                unit: "gram".to_string(),
                nature: ResourceNature::Consumable,
                storable,
                transformable: true,
                transferable: true,
                location_dependent: false,
            })
            .unwrap();
    }
    if o.fail.is_some_and(|(_, f)| f == Fail::Expiry) {
        world
            .add_invariant(Invariant {
                name: "no-expiry".to_string(),
                check: Box::new(|_, changes| {
                    if changes.iter().any(|c| matches!(c, Change::Expired { .. })) {
                        Err("nothing may expire".into())
                    } else {
                        Ok(())
                    }
                }),
            })
            .unwrap();
    }
    let mut tx = world
        .begin(TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    let e0 = tx.create_entity("Zorp", &[]).unwrap();
    tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    let grow: Run = Box::new(move |tick| {
        let day = tick.number();
        let mut tx = tick.begin("grow", None, &[], &[])?;
        if o.fail == Some((day, Fail::Process)) {
            return Err("boom".into());
        }
        if o.fail == Some((day, Fail::Refusal)) {
            tx.remove(e0, "gloop", 1_000)?;
        }
        if o.fail == Some((day, Fail::Expiry)) {
            tx.add(e0, "wibble", 1)?;
        }
        tx.add(e0, "gloop", 1)?;
        tx.set_property(e0, "n", Value::Integer(day as i64 * o.scale))?;
        tx.commit()?;
        Ok(())
    });
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: vec!["alpha".to_string()],
        processes: vec![process("grow", "alpha", "day", grow)],
    };
    Simulation::start(world, schedule, 7).unwrap()
}

fn look(sim: &Simulation) -> Vec<String> {
    let w = sim.world();
    let mut out = vec![
        format!("tick {}", sim.tick()),
        format!("{:?}", w.check_stocks()),
    ];
    for e in w.entity_ids() {
        out.push(format!(
            "{e:?} {} {} {:?} {:?} {:?} {:?}",
            w.type_name(e).unwrap(),
            w.created_at(e).unwrap(),
            w.status(e).unwrap(),
            w.property(e, "n"),
            w.stock(e, "gloop"),
            w.stock(e, "wibble"),
        ));
    }
    out.push(format!(
        "{:?} {:?}",
        w.stock_flow("gloop"),
        w.stock_flow("wibble")
    ));
    out
}

fn stopped_at_3(fail: Fail) -> (Simulation, econlab_kernel::StepError) {
    let mut sim = mini(Opts {
        fail: Some((3, fail)),
        ..opts()
    });
    assert_eq!(sim.step(), Ok(1));
    assert_eq!(sim.step(), Ok(2));
    let error = sim.step().unwrap_err();
    (sim, error)
}

#[test]
fn a_stopped_simulation_refuses_a_snapshot_with_the_error_that_stopped_it() {
    use econlab_kernel::StepError;
    for fail in [Fail::Process, Fail::Refusal, Fail::Expiry] {
        let (sim, error) = stopped_at_3(fail);
        let expected = |e: &StepError| match fail {
            Fail::Process | Fail::Refusal => matches!(e, StepError::Process { tick: 3, .. }),
            Fail::Expiry => matches!(e, StepError::Refused { tick: 3, .. }),
        };
        assert!(expected(&error), "{error:?}");
        for _ in 0..2 {
            assert_eq!(sim.snapshot().err(), Some(error.clone()));
        }
    }
}

#[test]
fn restoring_a_good_snapshot_into_a_stopped_simulation_lets_it_step_again() {
    for fail in [Fail::Process, Fail::Refusal, Fail::Expiry] {
        let (mut sim, error) = stopped_at_3(fail);
        assert_eq!(sim.step(), Err(error));
        let mut twin = mini(opts());
        assert_eq!(twin.step(), Ok(1));
        let snapshot = twin.snapshot().unwrap();
        sim.restore(&snapshot).unwrap();
        assert_eq!(sim.tick(), 1);
        assert_eq!(sim.step(), Ok(2));
        assert_eq!(twin.step(), Ok(2));
        assert_eq!(look(&sim), look(&twin));
    }
}

#[test]
fn a_refused_restore_changes_nothing_and_the_simulation_carries_on_like_an_untouched_twin() {
    let ahead = |o: Opts| {
        let mut sim = mini(o);
        for day in 1..=5 {
            assert_eq!(sim.step(), Ok(day));
        }
        sim.snapshot().unwrap()
    };
    let refused = [
        (
            "an extra type",
            ahead(Opts {
                extra_type: true,
                ..opts()
            }),
        ),
        (
            "an extra resource",
            ahead(Opts {
                extra_resource: true,
                ..opts()
            }),
        ),
        (
            "a missing resource",
            ahead(Opts {
                drop_resource: true,
                ..opts()
            }),
        ),
        (
            "a value out of the type's range",
            ahead(Opts {
                max: 100,
                scale: 10,
                ..opts()
            }),
        ),
    ];
    let wanted = |o: Opts| {
        let mut sim = mini(o);
        assert_eq!(sim.step(), Ok(1));
        assert_eq!(sim.step(), Ok(2));
        sim
    };
    let mut target = wanted(opts());
    let mut twin = wanted(opts());
    for (name, snapshot) in &refused {
        assert!(target.restore(snapshot).is_err(), "{name}");
        assert_eq!(look(&target), look(&twin), "{name}");
    }
    // Targets that lack a type or resource the snapshot has, or the reverse.
    let wide = ahead(opts());
    let mut other = wanted(Opts {
        extra_type: true,
        ..opts()
    });
    assert!(other.restore(&wide).is_err());
    let mut other = wanted(Opts {
        extra_resource: true,
        ..opts()
    });
    assert!(other.restore(&wide).is_err());

    assert_eq!(
        format!("{:?}", target.take_events()),
        format!("{:?}", twin.take_events())
    );
    for day in 3..=8 {
        assert_eq!(target.step(), Ok(day));
        assert_eq!(twin.step(), Ok(day));
        assert_eq!(look(&target), look(&twin));
        assert_eq!(
            format!("{:?}", target.take_events()),
            format!("{:?}", twin.take_events())
        );
    }
}

#[test]
fn a_refused_restore_leaves_untaken_events_in_place() {
    let mut target = mini(opts());
    let mut twin = mini(opts());
    for _ in 0..2 {
        target.step().unwrap();
        twin.step().unwrap();
    }
    let bad = mini(Opts {
        extra_type: true,
        ..opts()
    })
    .snapshot()
    .unwrap();
    assert!(target.restore(&bad).is_err());
    let events = target.take_events();
    assert!(!events.is_empty());
    assert_eq!(format!("{events:?}"), format!("{:?}", twin.take_events()));
}

#[test]
fn a_refused_restore_into_a_stopped_simulation_leaves_it_stopped() {
    for fail in [Fail::Process, Fail::Refusal, Fail::Expiry] {
        let (mut sim, error) = stopped_at_3(fail);
        let before = look(&sim);
        let bad = mini(Opts {
            extra_type: true,
            ..opts()
        })
        .snapshot()
        .unwrap();
        assert!(sim.restore(&bad).is_err());
        assert_eq!(look(&sim), before);
        assert_eq!(sim.step(), Err(error.clone()));
        assert_eq!(sim.snapshot().err(), Some(error));
    }
}

#[test]
fn restoring_into_a_simulation_that_has_stepped_leaves_no_events_to_take() {
    let mut source = mini(opts());
    source.step().unwrap();
    let snapshot = source.snapshot().unwrap();
    let mut target = mini(opts());
    for _ in 0..4 {
        target.step().unwrap();
    }
    target.restore(&snapshot).unwrap();
    assert_eq!(target.tick(), 1);
    assert!(target.take_events().is_empty());
}

fn living_by_type(sim: &Simulation) -> Vec<Vec<EntityId>> {
    ["Zorp", "Thing", "Nothing"]
        .map(|t| sim.world().living(t).collect())
        .to_vec()
}

#[test]
fn restoring_rebuilds_the_living_from_the_snapshot_and_drops_stale_entries() {
    let mut a = build();
    for _ in 1..=10 {
        a.step().unwrap();
    }
    // Some entities are ended or archived by now, so living is a strict subset.
    let all: Vec<EntityId> = a.world().entity_ids().collect();
    let living = living_by_type(&a);
    assert!(living.iter().map(Vec::len).sum::<usize>() < all.len());
    let snapshot = a.snapshot().unwrap();

    // A target that stopped earlier: it has living entities `a` no longer has, and lacks the later ones.
    let mut early = build();
    for _ in 1..=3 {
        early.step().unwrap();
    }
    assert_ne!(living_by_type(&early), living);
    early.restore(&snapshot).unwrap();
    assert_eq!(living_by_type(&early), living);

    // And one that ran further, with entities `a` never had.
    let mut late = build();
    for _ in 1..=14 {
        late.step().unwrap();
    }
    late.restore(&snapshot).unwrap();
    assert_eq!(living_by_type(&late), living);

    // The rebuilt index keeps following the run.
    a.step().unwrap();
    early.step().unwrap();
    assert_eq!(living_by_type(&early), living_by_type(&a));
}
