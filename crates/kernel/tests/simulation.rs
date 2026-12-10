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
