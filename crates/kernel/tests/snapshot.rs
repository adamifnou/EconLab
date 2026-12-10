use econlab_kernel::{
    Calendar, EntityId, EntityType, Period, Process, Property, Resource, ResourceNature, Schedule,
    Simulation, Status, Tick, TransactionInfo, Value, ValueType, World,
};

type Run = Box<dyn Fn(&mut Tick<'_>) -> Result<(), Box<dyn std::error::Error>>>;

const PROPS: [&str; 7] = ["n", "f", "s", "r", "mood", "ok", "m"];
const RESOURCES: [&str; 2] = ["gloop", "wibble"];

fn prop(name: &str, value_type: ValueType) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: true,
        default: Value::Null,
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
