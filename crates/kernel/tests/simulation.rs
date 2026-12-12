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
    let mut sim = Simulation::start(world, schedule, 0).unwrap();
    assert_eq!(sim.tick(), 0);
    assert_eq!(
        kinds_and_ticks(sim.take_events()),
        vec![("setup".to_string(), 0)]
    );

    for t in 1..=3u64 {
        assert_eq!(sim.step(), Ok(t));
        assert_eq!(sim.tick(), t);
        let expected: Vec<_> = ["a1", "a2", "b1", "b2"]
            .map(|k| (k.to_string(), t))
            .to_vec();
        assert_eq!(kinds_and_ticks(sim.take_events()), expected);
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
    let mut sim = Simulation::start(world, schedule, 0).unwrap();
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
        let got = Simulation::start(world, schedule, 0).err();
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
    assert!(Simulation::start(World::new(), edge, 0).err().is_none());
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
    let mut sim = Simulation::start(world, schedule, 0).unwrap();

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

type Run = Box<dyn Fn(&mut Tick<'_>) -> Result<(), Box<dyn std::error::Error>>>;

fn custom(name: &str, phase: &str, every: &str, offset: u64, run: Run) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: every.to_string(),
        offset,
        run,
    }
}

/// Commits one `add` of `amount` of `resource` to `e` on every tick.
fn adder(
    name: &str,
    phase: &str,
    e: econlab_kernel::EntityId,
    resource: &'static str,
    amount: i64,
) -> Process {
    let kind = name.to_string();
    let run: Run = Box::new(move |tick| {
        let mut tx = tick.begin(&kind, None, &[], &[])?;
        tx.add(e, resource, amount)?;
        tx.commit()?;
        Ok(())
    });
    custom(name, phase, "day", 0, run)
}

fn kinds_and_ticks(events: Vec<econlab_kernel::Event>) -> Vec<(String, u64)> {
    events
        .into_iter()
        .map(|ev| (ev.info.kind, ev.info.tick))
        .collect()
}

fn gloop_wibble_world() -> (World, econlab_kernel::EntityId) {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    gloop_and_wibble(&mut world);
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
    (world, e)
}

#[test]
fn a_process_error_stops_the_step_keeps_earlier_commits_and_stops_the_simulation() {
    use econlab_kernel::StepError;
    let (world, e) = gloop_wibble_world();
    let p2: Run = Box::new(move |tick| {
        let mut tx = tick.begin("p2", None, &[], &[])?;
        tx.add(e, "gloop", 1)?;
        tx.commit()?;
        if tick.number() == 2 {
            let mut open = tick.begin("open", None, &[], &[])?;
            open.add(e, "gloop", 10)?;
            return Err("boom".into());
        }
        Ok(())
    });
    let processes = vec![
        adder("p1", "alpha", e, "wibble", 2),
        custom("p2", "alpha", "day", 0, p2),
        adder("p3", "beta", e, "gloop", 100),
    ];
    let mut sim = Simulation::start(
        world,
        schedule("day", &[], &["alpha", "beta"], processes),
        0,
    )
    .unwrap();
    assert_eq!(sim.step(), Ok(1));
    let want = [("p1", 1), ("p2", 1), ("p3", 1), ("expire", 1)].map(|(k, t)| (k.to_string(), t));
    assert_eq!(kinds_and_ticks(sim.take_events())[1..], want);

    let error = StepError::Process {
        tick: 2,
        phase: "alpha".to_string(),
        process: "p2".to_string(),
        reason: "boom".to_string(),
    };
    assert_eq!(sim.step(), Err(error.clone()));
    let message = error.to_string();
    assert!(
        ["2", "alpha", "p2", "boom"]
            .iter()
            .all(|n| message.contains(n)),
        "{message}"
    );
    // p1 and p2's commit stay; the open transaction, p3 and the expiry did not happen.
    let want = [("p1", 2), ("p2", 2)].map(|(k, t)| (k.to_string(), t));
    assert_eq!(kinds_and_ticks(sim.take_events()), want);
    assert_eq!(sim.world().stock(e, "gloop"), Ok(102));
    assert_eq!(sim.world().stock(e, "wibble"), Ok(2));
    for _ in 0..2 {
        assert_eq!(sim.step(), Err(error.clone()));
    }
    assert!(sim.take_events().is_empty());
    assert_eq!(sim.tick(), 1);
    assert_eq!(sim.world().stock(e, "gloop"), Ok(102));
}

#[test]
fn refused_and_uncommitted_transactions_change_nothing_and_do_not_stop_the_run() {
    use econlab_kernel::TransactionError;
    let (world, e) = gloop_wibble_world();
    let handler: Run = Box::new(move |tick| {
        let mut tx = tick.begin("dropped", None, &[], &[])?;
        tx.add(e, "gloop", 5)?;
        drop(tx);
        let mut tx = tick.begin("refused", None, &[], &[])?;
        assert!(tx.add(e, "nope", 1).is_err());
        assert!(tx.commit().is_err());
        let tx = tick.begin("empty", None, &[], &[])?;
        assert_eq!(tx.commit().err(), Some(TransactionError::NothingToCommit));
        assert_eq!(
            tick.begin("", None, &[], &[]).err(),
            Some(TransactionError::EmptyKind)
        );
        assert_eq!(tick.stock(e, "gloop"), Ok(tick.number() as i64 - 1));
        Ok(())
    });
    let processes = vec![
        custom("handler", "alpha", "day", 0, handler),
        adder("after", "beta", e, "gloop", 1),
    ];
    let mut sim = Simulation::start(
        world,
        schedule("day", &[], &["alpha", "beta"], processes),
        0,
    )
    .unwrap();
    sim.take_events();
    for t in 1..=3u64 {
        assert_eq!(sim.step(), Ok(t));
        assert_eq!(
            kinds_and_ticks(sim.take_events()),
            vec![("after".to_string(), t)]
        );
    }
    assert_eq!(sim.world().stock(e, "gloop"), Ok(3));
    let flow = sim.world().stock_flow("gloop").unwrap();
    assert_eq!((flow.inflows, flow.outflows), (3, 0));
}

fn long_model(
    take_each_step: bool,
) -> (
    Vec<i64>,
    Vec<econlab_kernel::StockFlow>,
    Vec<econlab_kernel::Event>,
) {
    let (world, _) = gloop_wibble_world();
    let pick = |tick: &Tick<'_>| {
        let ids: Vec<_> = tick.entity_ids().collect();
        ids[tick.number() as usize % ids.len()]
    };
    let work: Run = Box::new(move |tick| {
        let (e, n) = (pick(tick), tick.number() as i64 % 5 + 1);
        let mut tx = tick.begin("work", None, &[], &[])?;
        tx.add(e, "wibble", n)?;
        tx.commit()?;
        Ok(())
    });
    let bake: Run = Box::new(move |tick| {
        let e = pick(tick);
        let mut tx = tick.begin("bake", Some(e), &[], &[])?;
        tx.transform(e, &[("wibble", 1)], &[("gloop", 2)])?;
        tx.commit()?;
        Ok(())
    });
    let give: Run = Box::new(move |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("give", None, &[], &[])?;
        let _ = tx.transfer(ids[0], ids[ids.len() - 1], "gloop", 1);
        let _ = tx.commit();
        Ok(())
    });
    let spawn: Run = Box::new(move |tick| {
        let mut tx = tick.begin("spawn", None, &[], &[])?;
        tx.create_entity("Zorp", &[])?;
        tx.commit()?;
        Ok(())
    });
    let greedy: Run = Box::new(move |tick| {
        let e = pick(tick);
        let mut tx = tick.begin("greedy", None, &[], &[])?;
        assert!(tx.remove(e, "gloop", 1000).is_err());
        assert!(tx.commit().is_err());
        Ok(())
    });
    let processes = vec![
        custom("work", "alpha", "day", 0, work),
        custom("bake", "beta", "week", 2, bake),
        custom("give", "beta", "week", 0, give),
        custom("spawn", "gamma", "month", 0, spawn),
        custom("greedy", "gamma", "month", 1, greedy),
    ];
    let periods = [("week", 7), ("month", 30)];
    let plan = schedule("day", &periods, &["alpha", "beta", "gamma"], processes);
    let mut sim = Simulation::start(world, plan, 0).unwrap();
    let mut events = vec![];
    for t in 1..=70u64 {
        assert_eq!(sim.step(), Ok(t));
        if take_each_step {
            events.extend(sim.take_events());
        }
    }
    events.extend(sim.take_events());
    assert_eq!(sim.world().check_stocks(), Ok(()));
    let world = sim.world();
    let stocks = world
        .entity_ids()
        .flat_map(|e| ["gloop", "wibble"].map(|r| world.stock(e, r).unwrap()))
        .collect();
    let flows = ["gloop", "wibble"]
        .map(|r| world.stock_flow(r).unwrap())
        .to_vec();
    (stocks, flows, events)
}

#[test]
fn the_same_model_gives_identical_results_whether_or_not_events_are_taken_along_the_way() {
    let (stocks, flows, events) = long_model(false);
    assert_eq!(
        stocks.len(),
        2 * 3,
        "setup entity plus spawns at ticks 30 and 60"
    );
    assert!(flows[1].inflows > 0, "{flows:?}");
    // Bake runs on ticks 2, 9, ..., 65: ten times, 2 gloop each.
    assert_eq!(flows[0].inflows, 20);
    assert!(events.iter().any(|ev| ev.info.kind == "expire"));
    assert_eq!(
        long_model(false),
        (stocks.clone(), flows.clone(), events.clone())
    );
    assert_eq!(long_model(true), (stocks, flows, events));
}

/// Each tick: "first" adds 1 gloop; "second" and "third" add as much as the events they can see.
/// On tick 3 a last process fails the step.
fn events_seen_run(take_each_step: bool) -> (i64, Vec<econlab_kernel::Event>) {
    use econlab_kernel::StepError;
    let (world, e) = gloop_wibble_world();
    let second: Run = Box::new(move |tick| {
        let mut tx = tick.begin("second", None, &[], &[])?;
        let seen = tx.events().len() as i64;
        tx.add(e, "gloop", seen)?;
        tx.commit()?;
        Ok(())
    });
    let third: Run = Box::new(move |tick| {
        let seen = tick.events().len() as i64;
        let mut tx = tick.begin("third", None, &[], &[])?;
        tx.add(e, "gloop", seen)?;
        tx.commit()?;
        Ok(())
    });
    let boom: Run = Box::new(|tick| match tick.number() {
        3 => Err("boom".into()),
        _ => Ok(()),
    });
    let processes = vec![
        adder("first", "alpha", e, "gloop", 1),
        custom("second", "beta", "day", 0, second),
        custom("third", "gamma", "day", 0, third),
        custom("boom", "delta", "day", 0, boom),
    ];
    let phases = ["alpha", "beta", "gamma", "delta"];
    let mut sim = Simulation::start(world, schedule("day", &[], &phases, processes), 0).unwrap();
    let mut events = vec![];
    for t in 1..=3u64 {
        let result = sim.step();
        match t {
            3 => assert!(matches!(result, Err(StepError::Process { tick: 3, .. }))),
            _ => assert_eq!(result, Ok(t)),
        }
        if take_each_step {
            events.extend(sim.take_events());
        }
    }
    events.extend(sim.take_events());
    (sim.world().stock(e, "gloop").unwrap(), events)
}

#[test]
fn processes_see_only_the_current_ticks_events_whether_or_not_the_host_takes_events() {
    // Per tick: first 1, second sees 1, third sees 2 = 4; three ticks (the last one failing late).
    let (stock, events) = events_seen_run(false);
    assert_eq!(stock, 12);
    assert_eq!(events_seen_run(true), (stock, events.clone()));
    let mut want = vec![("setup".to_string(), 0)];
    for t in 1..=3 {
        want.extend(["first", "second", "third"].map(|k| (k.to_string(), t)));
    }
    assert_eq!(kinds_and_ticks(events.clone()), want);
    for (i, ev) in events.iter().enumerate() {
        assert!(events[..i].iter().all(|earlier| earlier.id != ev.id));
    }
}

#[test]
fn an_event_made_through_a_tick_carries_its_exact_source_related_and_causes() {
    let (mut world, e) = gloop_wibble_world();
    let mut tx = world
        .begin(TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })
        .unwrap();
    let other = tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    let run: Run = Box::new(move |tick| {
        let mut tx = tick.begin("first", None, &[], &[])?;
        tx.add(e, "gloop", 1)?;
        let cause = tx.commit()?;
        let mut tx = tick.begin("second", Some(e), &[other, e], &[cause])?;
        tx.add(e, "gloop", 1)?;
        tx.commit()?;
        Ok(())
    });
    let processes = vec![custom("both", "alpha", "day", 0, run)];
    let mut sim = Simulation::start(world, schedule("day", &[], &["alpha"], processes), 0).unwrap();
    sim.step().unwrap();
    let events = sim.take_events();
    assert_eq!(
        events[3].info,
        TransactionInfo {
            kind: "second".to_string(),
            tick: 1,
            source: Some(e),
            related: vec![other, e],
            causes: vec![events[2].id],
        }
    );
}

/// A world whose tick t commits t % 3 + 1 events of kind "spawn", after one "setup" event at tick 0.
fn bursty_sim() -> Simulation {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let info = TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    let spawn: Run = Box::new(|tick| {
        for _ in 0..tick.number() % 3 + 1 {
            let mut tx = tick.begin("spawn", None, &[], &[])?;
            tx.create_entity("Zorp", &[])?;
            tx.commit()?;
        }
        Ok(())
    });
    let plan = schedule(
        "day",
        &[],
        &["alpha"],
        vec![custom("spawn", "alpha", "day", 0, spawn)],
    );
    Simulation::start(world, plan, 0).unwrap()
}

#[test]
fn retaining_n_ticks_keeps_exactly_the_last_n_completed_ticks_plus_the_current_one() {
    // The whole history, by running with the default and taking everything at the end.
    let mut full = bursty_sim();
    for _ in 1..=12 {
        full.step().unwrap();
    }
    let history = full.take_events();
    assert_eq!(
        history.len(),
        1 + (1..=12u64).map(|t| (t % 3 + 1) as usize).sum::<usize>()
    );

    // Default: nothing dropped, nothing lost, after every step.
    let mut keep_all = bursty_sim();
    for t in 1..=12u64 {
        keep_all.step().unwrap();
        assert_eq!(keep_all.dropped_events(), 0, "default, tick {t}");
    }
    assert_eq!(keep_all.take_events(), history);

    for n in [0u64, 1, 3] {
        for t in 1..=12u64 {
            // A fresh run to tick t, so that taking the events does not alter later ticks.
            let mut sim = bursty_sim();
            sim.retain_events(Some(n));
            for _ in 1..=t {
                sim.step().unwrap();
            }
            let oldest = t.saturating_sub(n);
            let expected: Vec<_> = history
                .iter()
                .filter(|e| e.info.tick >= oldest && e.info.tick <= t)
                .cloned()
                .collect();
            let dropped = history.iter().filter(|e| e.info.tick < oldest).count() as u64;
            assert_eq!(sim.dropped_events(), dropped, "n={n}, tick {t}");
            assert_eq!(sim.take_events(), expected, "n={n}, tick {t}");
        }
    }
}

fn bursty_history(ticks: u64) -> Vec<econlab_kernel::Event> {
    let mut sim = bursty_sim();
    for _ in 1..=ticks {
        sim.step().unwrap();
    }
    sim.take_events()
}

fn before(history: &[econlab_kernel::Event], tick: u64) -> u64 {
    history.iter().filter(|e| e.info.tick < tick).count() as u64
}

#[test]
fn a_changed_retention_applies_from_the_next_tick_and_none_stops_dropping() {
    let history = bursty_history(8);
    let from = |lo: u64, hi: u64| -> Vec<_> {
        history
            .iter()
            .filter(|e| e.info.tick >= lo && e.info.tick <= hi)
            .cloned()
            .collect()
    };

    // Tightening: nothing is dropped until the next tick starts.
    let mut sim = bursty_sim();
    sim.retain_events(Some(1));
    for _ in 1..=4 {
        sim.step().unwrap();
    }
    assert_eq!(sim.dropped_events(), before(&history, 3));
    sim.retain_events(Some(0));
    assert_eq!(sim.dropped_events(), before(&history, 3));
    sim.step().unwrap();
    assert_eq!(sim.dropped_events(), before(&history, 5));
    assert_eq!(sim.take_events(), from(5, 5));

    // Back to None: dropping stops, and later events all stay.
    let mut sim = bursty_sim();
    sim.retain_events(Some(1));
    for _ in 1..=4 {
        sim.step().unwrap();
    }
    sim.retain_events(None);
    for _ in 5..=8 {
        sim.step().unwrap();
    }
    assert_eq!(sim.dropped_events(), before(&history, 3));
    assert_eq!(sim.take_events(), from(3, 8));
}

#[test]
fn taking_events_mid_run_resets_only_what_was_taken() {
    let history = bursty_history(8);
    let mut sim = bursty_sim();
    sim.retain_events(Some(1));
    for _ in 1..=4 {
        sim.step().unwrap();
    }
    let dropped = sim.dropped_events();
    let taken = sim.take_events();
    assert_eq!(
        taken.len() as u64,
        before(&history, 5) - before(&history, 3)
    );
    assert_eq!(sim.dropped_events(), dropped);
    assert!(sim.take_events().is_empty());

    // Tick 5 keeps tick 4 in principle, but it was taken: only tick 5's events remain.
    sim.step().unwrap();
    assert_eq!(sim.dropped_events(), dropped);
    let tick5: Vec<_> = history
        .iter()
        .filter(|e| e.info.tick == 5)
        .cloned()
        .collect();
    assert_eq!(sim.take_events(), tick5);

    // Retention still bites afterwards: ticks 6, 7 and 8 leave only 7 and 8.
    for _ in 6..=8 {
        sim.step().unwrap();
    }
    let last_two: Vec<_> = history
        .iter()
        .filter(|e| e.info.tick >= 7)
        .cloned()
        .collect();
    assert_eq!(
        sim.dropped_events(),
        dropped + history.iter().filter(|e| e.info.tick == 6).count() as u64
    );
    assert_eq!(sim.take_events(), last_two);
}

#[test]
fn over_ten_thousand_ticks_with_retention_ten_untaken_events_stay_within_eleven_ticks_worth() {
    let mut sim = bursty_sim();
    sim.retain_events(Some(10));
    // Per-tick counts repeat 1, 2, 3. Three whole cycles make 18; the best 2 extra ticks add 5 (2 then 3).
    let per_tick = |t: u64| (t % 3 + 1) as usize;
    let most_in_11 = (0..3u64)
        .map(|s| (s..s + 11).map(per_tick).sum::<usize>())
        .max()
        .unwrap();
    assert_eq!(most_in_11, 23);
    for t in 1..=10_000u64 {
        sim.step().unwrap();
        // Peeking would reset; so count through the dropped counter and the total made so far.
        let made: usize = 1 + (1..=t).map(per_tick).sum::<usize>();
        let untaken = made as u64 - sim.dropped_events();
        assert!(
            untaken as usize <= most_in_11,
            "tick {t}: {untaken} untaken"
        );
    }
    assert!(sim.take_events().len() <= most_in_11);
}

#[test]
fn a_restored_simulation_counts_no_drops_and_keeps_everything_by_default() {
    let mut a = bursty_sim();
    a.retain_events(Some(0));
    for _ in 1..=5 {
        a.step().unwrap();
    }
    assert!(a.dropped_events() > 0);
    let snapshot = a.snapshot().unwrap();

    let mut b = bursty_sim();
    b.restore(&snapshot).unwrap();
    assert_eq!(b.dropped_events(), 0);
    let mut all = 0;
    for t in 6..=10u64 {
        b.step().unwrap();
        all += (t % 3 + 1) as usize;
    }
    assert_eq!(b.dropped_events(), 0);
    assert_eq!(b.take_events().len(), all);
}

/// 100 living entities holding gloop, and `ended` ended ones holding nothing. Each tick, every living
/// entity passes gloop on and makes some wibble (non-storable) that must expire.
fn world_with_dead(ended: usize) -> Simulation {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    gloop_and_wibble(&mut world);
    let setup = TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(setup).unwrap();
    for _ in 0..ended {
        let id = tx.create_entity("Zorp", &[]).unwrap();
        tx.set_status(id, econlab_kernel::Status::Ended).unwrap();
    }
    let living: Vec<_> = (0..100)
        .map(|_| {
            let id = tx.create_entity("Zorp", &[]).unwrap();
            tx.add(id, "gloop", 1000).unwrap();
            id
        })
        .collect();
    tx.commit().unwrap();
    let work: Run = Box::new(move |tick| {
        for i in (0..100).chain(0..100) {
            let mut tx = tick.begin("work", None, &[], &[])?;
            tx.transfer(living[i], living[(i + 1) % 100], "gloop", 1)?;
            tx.add(living[i], "wibble", 1)?;
            tx.commit()?;
        }
        Ok(())
    });
    let plan = schedule(
        "day",
        &[],
        &["alpha"],
        vec![custom("work", "alpha", "day", 0, work)],
    );
    Simulation::start(world, plan, 0).unwrap()
}

/// The best time over a few repeats of 100 ticks, building the world outside the timing.
// Timing is what is measured here, not simulated, so the wall clock is allowed (ADR 0002).
#[allow(clippy::disallowed_types)]
fn best_of_100_ticks(ended: usize) -> std::time::Duration {
    (0..3)
        .map(|_| {
            let mut sim = world_with_dead(ended);
            let start = std::time::Instant::now();
            for _ in 0..100 {
                sim.step().unwrap();
            }
            start.elapsed()
        })
        .min()
        .unwrap()
}

#[test]
fn a_tick_costs_no_more_with_a_hundred_thousand_ended_entities_than_with_none() {
    let none = best_of_100_ticks(0);
    let many = best_of_100_ticks(100_000);
    assert!(
        many < none * 3,
        "100 ticks took {many:?} with 100,000 ended entities and {none:?} with none (ratio {:.1})",
        many.as_secs_f64() / none.as_secs_f64()
    );
}
