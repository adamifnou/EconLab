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
