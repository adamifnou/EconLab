use econlab_kernel::{
    Calendar, EntityType, Process, Resource, ResourceNature, Schedule, Simulation, Tick,
    TransactionInfo, World,
};

fn zorp_type() -> EntityType {
    EntityType {
        name: "Zorp".to_string(),
        version: 1,
        properties: vec![],
    }
}

/// Reads gloop (earlier processes this tick must already be visible), then adds one more.
fn process(name: &str, phase: &str, position: i64, e: econlab_kernel::EntityId) -> Process {
    let kind = name.to_string();
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            let t = tick.number() as i64;
            assert_eq!(tick.stock(e, "gloop"), Ok(4 * (t - 1) + position));
            let mut tx = tick.begin(&kind, None, &[], &[])?;
            tx.add(e, "gloop", 1)?;
            tx.commit()?;
            Ok(())
        }),
    }
}

#[test]
fn phases_run_in_declared_order_and_processes_in_listed_order_within_each_tick() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let gloop = Resource {
        name: "gloop".to_string(),
        unit: "gram".to_string(),
        nature: ResourceNature::Durable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    };
    world.register_resource(gloop).unwrap();
    let mut tx = world
        .begin(TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    let e = tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();

    // Listed interleaved; "gamma" has no processes. Run order: a1 a2 b1 b2.
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: ["alpha", "beta", "gamma"].map(String::from).to_vec(),
        processes: vec![
            process("b1", "beta", 2, e),
            process("a1", "alpha", 0, e),
            process("b2", "beta", 3, e),
            process("a2", "alpha", 1, e),
        ],
    };
    let mut sim = Simulation::start(world, schedule).unwrap();
    assert_eq!(sim.tick(), 0);
    let kinds = |events: Vec<econlab_kernel::Event>| -> Vec<(String, u64)> {
        events
            .into_iter()
            .map(|ev| (ev.info.kind, ev.info.tick))
            .collect()
    };
    assert_eq!(kinds(sim.take_events()), vec![("setup".to_string(), 0)]);

    for t in 1..=3u64 {
        assert_eq!(sim.step(), Ok(t));
        assert_eq!(sim.tick(), t);
        let expected: Vec<_> = ["a1", "a2", "b1", "b2"]
            .map(|k| (k.to_string(), t))
            .to_vec();
        assert_eq!(kinds(sim.take_events()), expected);
    }
    assert_eq!(sim.world().stock(e, "gloop"), Ok(12));
}

fn periodic(name: &str, phase: &str, every: &str, offset: u64) -> Process {
    let kind = name.to_string();
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: every.to_string(),
        offset,
        run: Box::new(move |tick: &mut Tick<'_>| {
            let mut tx = tick.begin(&kind, None, &[], &[])?;
            tx.create_entity("Zorp", &[])?;
            tx.commit()?;
            Ok(())
        }),
    }
}

/// Runs 65 ticks and returns the ticks each process ran on, by process name.
fn ticks_run(with_daily: bool) -> Vec<(String, Vec<u64>)> {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let names = ["daily", "week0", "week3", "month0", "month1"];
    let mut processes = vec![
        periodic("week0", "early", "week", 0),
        periodic("week3", "early", "week", 3),
        periodic("month0", "late", "month", 0),
        periodic("month1", "late", "month", 1),
    ];
    if with_daily {
        processes.push(periodic("daily", "late", "day", 0));
    }
    let period = |name: &str, ticks| econlab_kernel::Period {
        name: name.to_string(),
        ticks,
    };
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![period("week", 7), period("month", 30)],
        },
        // "idle" has nothing due, ever.
        phases: ["early", "idle", "late"].map(String::from).to_vec(),
        processes,
    };
    let mut sim = Simulation::start(world, schedule).unwrap();
    let mut seen: Vec<(String, Vec<u64>)> = names.map(|n| (n.to_string(), vec![])).to_vec();
    for t in 1..=65u64 {
        assert_eq!(sim.step(), Ok(t));
        for ev in sim.take_events() {
            assert_eq!(ev.info.tick, t);
            let slot = seen.iter_mut().find(|(n, _)| *n == ev.info.kind).unwrap();
            slot.1.push(t);
        }
    }
    seen
}

#[test]
fn periodic_processes_run_on_exactly_the_ticks_their_period_and_offset_give() {
    let expected: Vec<(String, Vec<u64>)> = vec![
        ("daily".to_string(), (1..=65).collect()),
        ("week0".to_string(), vec![7, 14, 21, 28, 35, 42, 49, 56, 63]),
        ("week3".to_string(), vec![3, 10, 17, 24, 31, 38, 45, 52, 59]),
        ("month0".to_string(), vec![30, 60]),
        ("month1".to_string(), vec![1, 31, 61]),
    ];
    assert_eq!(ticks_run(true), expected);

    // Without the daily process many ticks have nothing due; they are still valid.
    let mut sparse = expected;
    sparse[0].1.clear();
    assert_eq!(ticks_run(false), sparse);
}

fn schedule(unit: &str, periods: &[(&str, u64)], phases: &[&str], procs: Vec<Process>) -> Schedule {
    Schedule {
        calendar: Calendar {
            unit: unit.to_string(),
            periods: periods
                .iter()
                .map(|(name, ticks)| econlab_kernel::Period {
                    name: name.to_string(),
                    ticks: *ticks,
                })
                .collect(),
        },
        phases: phases.iter().map(|p| p.to_string()).collect(),
        processes: procs,
    }
}

fn ran_world(at: u64) -> World {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let mut tx = world
        .begin(TransactionInfo {
            kind: "late".to_string(),
            tick: at,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    world
}

#[test]
fn start_refuses_each_bad_schedule_with_a_message_saying_why() {
    use econlab_kernel::ScheduleError as E;
    let s = String::from;
    let ok = || periodic("tick-tock", "alpha", "day", 0);
    let mut cases: Vec<(World, Schedule, E, Vec<&str>)> = vec![];
    let mut add = |schedule: Schedule, error: E, needles: Vec<&'static str>| {
        cases.push((World::new(), schedule, error, needles));
    };
    add(
        schedule("", &[], &["alpha"], vec![ok()]),
        E::EmptyUnit,
        vec![],
    );
    add(
        schedule("day", &[("", 7)], &["alpha"], vec![ok()]),
        E::EmptyPeriodName,
        vec![],
    );
    add(
        schedule("day", &[("day", 7)], &["alpha"], vec![ok()]),
        E::DuplicatePeriod(s("day")),
        vec!["day"],
    );
    add(
        schedule(
            "day",
            &[("wobble", 7), ("wobble", 9)],
            &["alpha"],
            vec![ok()],
        ),
        E::DuplicatePeriod(s("wobble")),
        vec!["wobble"],
    );
    add(
        schedule("day", &[("wobble", 0)], &["alpha"], vec![ok()]),
        E::ZeroLength(s("wobble")),
        vec!["wobble"],
    );
    add(
        schedule("day", &[], &["alpha", ""], vec![ok()]),
        E::EmptyPhaseName,
        vec![],
    );
    add(
        schedule("day", &[], &["alpha", "beta", "alpha"], vec![ok()]),
        E::DuplicatePhase(s("alpha")),
        vec!["alpha"],
    );
    add(
        schedule(
            "day",
            &[],
            &["alpha"],
            vec![periodic("", "alpha", "day", 0)],
        ),
        E::EmptyProcessName,
        vec![],
    );
    add(
        schedule(
            "day",
            &[],
            &["alpha", "beta"],
            vec![
                periodic("twin", "alpha", "day", 0),
                periodic("twin", "beta", "day", 0),
            ],
        ),
        E::DuplicateProcess(s("twin")),
        vec!["twin"],
    );
    add(
        schedule(
            "day",
            &[],
            &["alpha"],
            vec![periodic("lost", "nowhere", "day", 0)],
        ),
        E::UnknownPhase {
            process: s("lost"),
            phase: s("nowhere"),
        },
        vec!["lost", "nowhere"],
    );
    add(
        schedule(
            "day",
            &[],
            &["alpha"],
            vec![periodic("lost", "alpha", "fortnight", 0)],
        ),
        E::UnknownPeriod {
            process: s("lost"),
            period: s("fortnight"),
        },
        vec!["lost", "fortnight"],
    );
    add(
        schedule(
            "day",
            &[("wobble", 9)],
            &["alpha"],
            vec![periodic("far", "alpha", "wobble", 9)],
        ),
        E::OffsetTooLarge {
            process: s("far"),
            offset: 9,
            length: 9,
        },
        vec!["far", "9"],
    );
    add(
        schedule(
            "day",
            &[],
            &["alpha"],
            vec![periodic("far", "alpha", "day", 1)],
        ),
        E::OffsetTooLarge {
            process: s("far"),
            offset: 1,
            length: 1,
        },
        vec!["far", "1"],
    );
    let late = || schedule("day", &[], &["alpha"], vec![ok()]);
    cases.push((ran_world(5), late(), E::AlreadyRan { last: 5 }, vec!["5"]));
    let mut taken = ran_world(5);
    taken.take_events();
    cases.push((taken, late(), E::AlreadyRan { last: 5 }, vec!["5"]));

    for (world, schedule, error, needles) in cases {
        let got = Simulation::start(world, schedule).err();
        assert_eq!(got.as_ref(), Some(&error));
        let message = (&error as &dyn std::error::Error).to_string();
        assert!(
            !message.is_empty() && message != format!("{error:?}"),
            "{error:?}"
        );
        assert!(
            needles.iter().all(|n| message.contains(n)),
            "{error:?}: {message}"
        );
    }

    // The largest offset below the length is fine, for a period.
    let edge = schedule(
        "day",
        &[("wobble", 9)],
        &["alpha"],
        vec![periodic("edge", "alpha", "wobble", 8)],
    );
    assert!(Simulation::start(World::new(), edge).err().is_none());
}

fn gloop_and_wibble(world: &mut World) {
    for (name, storable) in [("gloop", true), ("wibble", false)] {
        let r = Resource {
            name: name.to_string(),
            unit: "gram".to_string(),
            nature: ResourceNature::Consumable,
            storable,
            transformable: true,
            transferable: true,
            location_dependent: false,
        };
        world.register_resource(r).unwrap();
    }
}

#[test]
fn closing_a_tick_expires_non_storable_stock_and_records_nothing_when_there_is_none() {
    use econlab_kernel::Change;
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    gloop_and_wibble(&mut world);
    let info = |kind: &str, tick| TransactionInfo {
        kind: kind.to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info("setup", 0)).unwrap();
    let e1 = tx.create_entity("Zorp", &[]).unwrap();
    let e2 = tx.create_entity("Zorp", &[]).unwrap();
    tx.add(e1, "gloop", 5).unwrap();
    tx.add(e1, "wibble", 2).unwrap();
    tx.add(e2, "wibble", 3).unwrap();
    tx.commit().unwrap();
    let expired = |entity, amount| Change::Expired {
        entity,
        resource: "wibble".to_string(),
        amount,
    };

    // Tick 1 and 3 leave wibble behind; tick 2 does not. "check" runs later in the same tick.
    let make = Process {
        name: "make".to_string(),
        phase: "alpha".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            let resource = if tick.number() == 2 {
                "gloop"
            } else {
                "wibble"
            };
            let amount = if tick.number() == 2 { 1 } else { 4 };
            let mut tx = tick.begin("make", None, &[], &[])?;
            tx.add(e1, resource, amount)?;
            tx.commit()?;
            Ok(())
        }),
    };
    let check = Process {
        name: "check".to_string(),
        phase: "beta".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            let want = if tick.number() == 2 { 0 } else { 4 };
            assert_eq!(tick.stock(e1, "wibble"), Ok(want));
            Ok(())
        }),
    };
    let schedule = schedule("day", &[], &["alpha", "beta"], vec![make, check]);
    let mut sim = Simulation::start(world, schedule).unwrap();

    assert_eq!(sim.world().stock(e1, "gloop"), Ok(5));
    assert_eq!(sim.world().stock(e1, "wibble"), Ok(0));
    assert_eq!(sim.world().stock(e2, "wibble"), Ok(0));
    let events = sim.take_events();
    assert_eq!(events.len(), 2);
    let last = events.last().unwrap();
    assert_eq!(last.info, info("expire", 0));
    assert_eq!(last.changes, vec![expired(e1, 2), expired(e2, 3)]);

    let added = |resource: &str, amount| Change::Added {
        entity: e1,
        resource: resource.to_string(),
        amount,
    };
    let steps = [
        vec![
            ("make", vec![added("wibble", 4)]),
            ("expire", vec![expired(e1, 4)]),
        ],
        vec![("make", vec![added("gloop", 1)])],
        vec![
            ("make", vec![added("wibble", 4)]),
            ("expire", vec![expired(e1, 4)]),
        ],
    ];
    for (i, expected) in steps.into_iter().enumerate() {
        let t = i as u64 + 1;
        assert_eq!(sim.step(), Ok(t));
        let events = sim.take_events();
        let got: Vec<_> = events
            .iter()
            .map(|ev| (ev.info.clone(), ev.changes.clone()))
            .collect();
        let want: Vec<_> = expected
            .into_iter()
            .map(|(kind, changes)| (info(kind, t), changes))
            .collect();
        assert_eq!(got, want);
    }
    assert_eq!(sim.world().stock(e1, "gloop"), Ok(6));
    assert_eq!(sim.world().stock(e1, "wibble"), Ok(0));
}
