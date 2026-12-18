use econlab_kernel::{
    Calendar, EntityId, EntityType, Event, Process, Random, RandomError, Resource, ResourceNature,
    Schedule, Simulation, StockFlow, Tick, TransactionInfo, World,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

fn single_schedule(processes: Vec<Process>) -> Schedule {
    Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: vec!["main".to_string()],
        processes,
    }
}

fn world_with_entities(count: usize) -> (World, Vec<EntityId>) {
    let mut world = World::new();
    let kind = EntityType {
        name: "Zorp".to_string(),
        version: 1,
        properties: vec![],
    };
    world.register_type(kind).unwrap();
    let info = TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    let ids = (0..count)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    (world, ids)
}

fn two_entities() -> (World, EntityId, EntityId) {
    let (world, ids) = world_with_entities(2);
    (world, ids[0], ids[1])
}

#[test]
fn seed_returns_the_seed_given() {
    for seed in [0, 1, 12345, u64::MAX] {
        let schedule = single_schedule(vec![]);
        let sim = Simulation::start(World::new(), schedule, seed).unwrap();
        assert_eq!(sim.seed(), seed);
    }
}

/// Expected values come from an independent Python calculation of Scope 4.
#[test]
fn setup_stream_draws_match_the_calculation_outside_the_kernel() {
    let cases: [(u64, &str, [u64; 3]); 3] = [
        (
            42,
            "prix",
            [0x17afd4c9af782751, 0x90ea9bcc8f2640e8, 0xf7c07b582dfdd43c],
        ),
        (
            7,
            "prix été",
            [0x54226ae20c72f0d9, 0x567e8843975639f8, 0x37f699e2d8b8d858],
        ),
        (
            u64::MAX,
            "",
            [0x291dfbb93a4a8ca7, 0xa8a97cf155ec1976, 0x7698d31c748934e9],
        ),
    ];
    for (seed, name, want) in cases {
        let mut random = Random::new(seed, name);
        let got = [random.next_u64(), random.next_u64(), random.next_u64()];
        assert_eq!(got, want, "seed {seed}, stream {name:?}");
    }
}

type Seen = Rc<RefCell<Vec<(String, u64, [u64; 2], [u64; 2], u64)>>>;

fn drawing_process(name: &str, seen: &Seen) -> Process {
    let (name, seen) = (name.to_string(), seen.clone());
    Process {
        name: name.clone(),
        phase: "main".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            let mut x = tick.random("x");
            let x2 = [x.next_u64(), x.next_u64()];
            let mut y = tick.random("y");
            let y2 = [y.next_u64(), y.next_u64()];
            let again = tick.random("x").next_u64();
            seen.borrow_mut()
                .push((name.clone(), tick.number(), x2, y2, again));
            Ok(())
        }),
    }
}

/// Expected values come from an independent Python calculation of Scope 4.
#[test]
fn process_streams_match_the_calculation_outside_the_kernel() {
    let seen: Seen = Rc::default();
    let schedule = single_schedule(vec![
        drawing_process("alpha", &seen),
        drawing_process("beta", &seen),
    ]);
    let mut sim = Simulation::start(World::new(), schedule, 99).unwrap();
    sim.step().unwrap();
    sim.step().unwrap();

    let a = |s: &str, t: u64, x: [u64; 2], y: [u64; 2]| (s.to_string(), t, x, y, x[0]);
    let want = vec![
        a(
            "alpha",
            1,
            [0x25799a120ea26134, 0x8e8b59bae720b429],
            [0x326a74572a0f98cd, 0x0f30d5d858fca55a],
        ),
        a(
            "beta",
            1,
            [0xe7b6c1fb8bf69005, 0x447959efa40341d7],
            [0x7aaaf4aab944ddaa, 0xe7396668233ae090],
        ),
        a(
            "alpha",
            2,
            [0x29c6a7ae170c6aca, 0xccef2c18a1a471f2],
            [0xdd4ba82a0785c365, 0x75d735666dbceb68],
        ),
        a(
            "beta",
            2,
            [0x308787e19fcfa1ce, 0xf5c74351b951560b],
            [0x4600768877b4273f, 0xc697e72ffe5a56d1],
        ),
    ];
    assert_eq!(*seen.borrow(), want);
}

fn two(random: &mut Random) -> [u64; 2] {
    [random.next_u64(), random.next_u64()]
}

/// Expected values come from an independent Python calculation of Scope 4.
#[test]
fn entity_streams_match_the_calculation_outside_the_kernel() {
    let (world, a, b) = two_entities();

    let parent = Random::new(5, "herd");
    assert_eq!(
        two(&mut parent.for_entity(a)),
        [0xf636d783749f1f4b, 0x110b46d99123501c]
    );
    assert_eq!(
        two(&mut parent.for_entity(b)),
        [0x217952741420dcf2, 0xfac2c91627dd3eaf]
    );
    // Order matters for pairs.
    let ab = two(&mut parent.for_entity(a).for_entity(b));
    let ba = two(&mut parent.for_entity(b).for_entity(a));
    assert_eq!(ab, [0x29382c3673ed8654, 0xdbed0fcf331cb4a6]);
    assert_eq!(ba, [0x185a6e723b8ff686, 0x7c3049680252d28f]);
    // The parent's earlier draws make no difference.
    let mut used = Random::new(5, "herd");
    for _ in 0..10 {
        used.next_u64();
    }
    assert_eq!(
        two(&mut used.for_entity(a)),
        [0xf636d783749f1f4b, 0x110b46d99123501c]
    );

    // An entity stream taken from a process stream (process "alpha", tick 3).
    let seen: Rc<RefCell<Vec<[u64; 2]>>> = Rc::default();
    let sink = seen.clone();
    let process = Process {
        name: "alpha".to_string(),
        phase: "main".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            if tick.number() == 3 {
                let mut parent = tick.random("herd");
                parent.next_u64();
                sink.borrow_mut().push(two(&mut parent.for_entity(b)));
            }
            Ok(())
        }),
    };
    let schedule = single_schedule(vec![process]);
    let mut sim = Simulation::start(world, schedule, 5).unwrap();
    for _ in 0..3 {
        sim.step().unwrap();
    }
    assert_eq!(
        *seen.borrow(),
        vec![[0x1d0936531d1e43bc, 0xe46a3ec694422c07]]
    );
}

/// Exact values come from an independent Python calculation of Scope 4: (x >> 11) / 2^53.
#[test]
fn fraction_matches_the_calculation_and_is_in_range_and_unbiased() {
    let mut luck = Random::new(11, "luck");
    for want in [0.4245392185240736, 0.3768382114879305, 0.06164889104419813] {
        assert_eq!(luck.fraction(), want);
    }
    let mut empty = Random::new(u64::MAX, "");
    for want in [0.16061375877533568, 0.6588361825178456, 0.4632694191427944] {
        assert_eq!(empty.fraction(), want);
    }

    const N: usize = 100_000;
    let mean_of = |mut next: Box<dyn FnMut() -> f64>| {
        let mut sum = 0.0;
        for _ in 0..N {
            let f = next();
            assert!((0.0..1.0).contains(&f), "{f} out of range");
            sum += f;
        }
        sum / N as f64
    };
    let mut random = Random::new(3, "mean");
    let mean = mean_of(Box::new(move || random.fraction()));
    assert!((mean - 0.5).abs() < 0.01, "mean {mean}");

    // First draw of each of 100,000 neighbouring entities.
    let (_world, ids) = world_with_entities(N);
    let mut ids = ids.into_iter();
    let parent = Random::new(3, "mean");
    let mean = mean_of(Box::new(move || {
        parent.for_entity(ids.next().unwrap()).fraction()
    }));
    assert!((mean - 0.5).abs() < 0.01, "entity mean {mean}");
}

/// Expected values come from an independent Python calculation of Scope 4, with unbounded integers.
#[test]
fn between_matches_the_calculation_and_refuses_an_empty_range() {
    let draw = |min: i64, max: i64, count: usize| -> Vec<i64> {
        let mut random = Random::new(21, "dice");
        (0..count)
            .map(|_| random.between(min, max).unwrap())
            .collect()
    };
    assert_eq!(draw(1, 10, 6), [4, 5, 9, 5, 3, 8]);
    assert_eq!(draw(-5, 5, 6), [-1, 0, 4, -1, -3, 3]);
    assert_eq!(
        draw(i64::MIN, i64::MAX, 4),
        [
            -2118880698580481598,
            -580447211423930657,
            5884710712389384901,
            -968531991962246747
        ]
    );
    // n = 2^63 + 1, so 6 of the 18 raw draws behind these 12 results are rejected and redrawn.
    assert_eq!(
        draw(i64::MIN, 0, 12),
        [
            -4901909624139353233,
            -5095952014408511278,
            -7367814504409852413,
            -2177507673665402495,
            -1835017458931351896,
            -2739490025368620346,
            -3731936600018999782,
            -3657845950653035365,
            -8728981291156949471,
            -8701200939827198194,
            -5701425582009116971,
            -3654915480886778282,
        ]
    );
    // n = 2^63 never redraws: the 6 results come from the first 6 raw draws.
    assert_eq!(
        draw(i64::MIN, -1, 6),
        [
            -5671126367717628703,
            -4901909624139353233,
            -1669330662232695454,
            -5095952014408511278,
            -7367814504409852413,
            -2177507673665402495,
        ]
    );
    assert_eq!(draw(7, 7, 3), [7, 7, 7]);
    assert_eq!(draw(i64::MAX, i64::MAX, 1), [i64::MAX]);

    // An empty range is refused, says why, and draws nothing.
    let mut random = Random::new(21, "dice");
    let error = random.between(5, 3).unwrap_err();
    assert_eq!(error, RandomError::EmptyRange { min: 5, max: 3 });
    let message = error.to_string();
    assert!(
        message.contains('5') && message.contains('3') && message.len() > 20,
        "{message}"
    );
    assert_eq!(random.next_u64(), 0x6298393b1fadc9c2);

    // 100,000 draws from 10 values: each comes up 9,500 to 10,500 times, none outside.
    let mut random = Random::new(8, "spread");
    let mut counts = [0u32; 10];
    for _ in 0..100_000 {
        let n = random.between(1, 10).unwrap();
        counts[(n - 1) as usize] += 1;
    }
    assert!(
        counts.iter().all(|c| (9_500..=10_500).contains(c)),
        "{counts:?}"
    );
}

/// Expected orders come from an independent Python calculation of Scope 4.
#[test]
fn shuffle_matches_the_calculation_and_gives_every_order_equally() {
    let mut random = Random::new(31, "deck");
    let mut items: Vec<u32> = (0..10).collect();
    random.shuffle(&mut items);
    assert_eq!(items, [1, 5, 2, 0, 3, 8, 6, 7, 9, 4]);
    // The second shuffle carries on from where the first stopped.
    let mut items: Vec<u32> = (0..10).collect();
    random.shuffle(&mut items);
    assert_eq!(items, [6, 4, 1, 0, 7, 3, 2, 8, 9, 5]);

    // Items that are not Copy all survive.
    let mut words: Vec<String> = "abcde".chars().map(String::from).collect();
    Random::new(31, "deck").shuffle(&mut words);
    assert_eq!(words, ["a", "b", "d", "e", "c"]);

    // Lists of 0 and 1 work and draw nothing.
    let mut random = Random::new(31, "deck");
    random.shuffle(&mut Vec::<u32>::new());
    random.shuffle(&mut [7]);
    assert_eq!(random.next_u64(), 0x7ef0a0f0ac9b7947);

    // 60,000 shuffles of 3 items: each of the 6 orders comes up 9,500 to 10,500 times.
    let mut random = Random::new(2, "orders");
    let mut counts = std::collections::BTreeMap::new();
    for _ in 0..60_000 {
        let mut items = [1, 2, 3];
        random.shuffle(&mut items);
        *counts.entry(items).or_insert(0u32) += 1;
    }
    assert_eq!(counts.len(), 6, "{counts:?}");
    assert!(
        counts.values().all(|c| (9_500..=10_500).contains(c)),
        "{counts:?}"
    );
}

type Records = Rc<RefCell<BTreeMap<(String, u64, &'static str), [u64; 3]>>>;

fn three(random: &mut Random) -> [u64; 3] {
    [random.next_u64(), random.next_u64(), random.next_u64()]
}

fn process_running(name: &str, run: impl Fn(&mut Tick<'_>) + 'static) -> Process {
    Process {
        name: name.to_string(),
        phase: "main".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(move |tick: &mut Tick<'_>| {
            run(tick);
            Ok(())
        }),
    }
}

#[test]
fn changing_any_one_of_seed_process_stream_tick_or_entity_changes_the_numbers() {
    // First draw of the stream, as seen by `process` at `tick`, optionally narrowed to an entity.
    let observe = |seed: u64, process: &str, stream: &str, tick: u64, entity: Option<usize>| {
        let (world, a, b) = two_entities();
        let ids = [a, b];
        let seen: Rc<RefCell<Option<u64>>> = Rc::default();
        let sink = seen.clone();
        let stream = stream.to_string();
        let run = move |t: &mut Tick<'_>| {
            if t.number() == tick {
                let random = t.random(&stream);
                let mut random = entity.map_or(random.clone(), |i| random.for_entity(ids[i]));
                *sink.borrow_mut() = Some(random.next_u64());
            }
        };
        let schedule = single_schedule(vec![process_running(process, run)]);
        let mut sim = Simulation::start(world, schedule, seed).unwrap();
        for _ in 0..tick {
            sim.step().unwrap();
        }
        seen.take().unwrap()
    };
    let values = [
        observe(1, "alpha", "x", 2, None),    // baseline
        observe(2, "alpha", "x", 2, None),    // seed
        observe(1, "beta", "x", 2, None),     // process
        observe(1, "alpha", "y", 2, None),    // stream name
        observe(1, "alpha", "x", 3, None),    // tick
        observe(1, "alpha", "x", 2, Some(0)), // entity: none versus one
        observe(1, "alpha", "x", 2, Some(1)), // entity: one versus another
        observe(1, "ab", "c", 2, None),       // the text boundary: ("ab", "c") ...
        observe(1, "a", "bc", 2, None),       // ... versus ("a", "bc")
        Random::new(1, "x").next_u64(),       // setup versus a process
    ];
    for (i, a) in values.iter().enumerate() {
        for (j, b) in values.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "cases {i} and {j} gave the same number");
        }
    }
}

#[test]
fn extra_draws_and_a_new_process_leave_every_other_stream_unchanged() {
    // Each process records its "y" stream and the "y" stream of entity b. With `burn`, the first
    // process first draws a lot from "x" and from entity a's "y" stream.
    let drawing =
        |name: &str, burn: bool, records: &Records, ids: [econlab_kernel::EntityId; 2]| {
            let (name, records) = (name.to_string(), records.clone());
            process_running(&name.clone(), move |tick| {
                let mut x = tick.random("x");
                let y = tick.random("y");
                if burn {
                    (0..7).for_each(|_| _ = x.next_u64());
                    let mut ya = y.for_entity(ids[0]);
                    (0..5).for_each(|_| _ = ya.next_u64());
                }
                let put = |label: &'static str, draws: [u64; 3]| {
                    records
                        .borrow_mut()
                        .insert((name.clone(), tick.number(), label), draws);
                };
                put("y", three(&mut y.clone()));
                put("yb", three(&mut y.for_entity(ids[1])));
                if !burn {
                    put("x", three(&mut x));
                    put("ya", three(&mut y.for_entity(ids[0])));
                }
            })
        };
    let run = |burn: bool, extra_process: bool| {
        let (world, a, b) = two_entities();
        let records: Records = Rc::default();
        let mut processes = vec![];
        if extra_process {
            processes.push(drawing("gamma", false, &records, [a, b]));
        }
        processes.push(drawing("alpha", burn, &records, [a, b]));
        processes.push(drawing("beta", false, &records, [a, b]));
        let mut sim = Simulation::start(world, single_schedule(processes), 4).unwrap();
        sim.step().unwrap();
        sim.step().unwrap();
        let mut records = records.take();
        records.retain(|key, _| key.0 != "gamma");
        records
    };
    let baseline = run(false, false);
    let mut want = baseline.clone();
    // Alpha's own burned streams are not compared: only "y" and "yb" are, which burning must not touch.
    want.retain(|key, _| !(key.0 == "alpha" && (key.2 == "x" || key.2 == "ya")));
    let mut burned = run(true, false);
    assert_eq!(burned, want, "extra draws moved other numbers");
    burned = run(false, true);
    assert_eq!(burned, baseline, "adding a process moved other numbers");
}

/// Entities, stocks, transfers and births all depend on random numbers.
fn run_model(seed: u64) -> (Vec<i64>, StockFlow, Vec<Event>) {
    let (mut world, ids) = world_with_entities(3);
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
    let info = TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    for e in ids {
        tx.add(e, "gloop", 100).unwrap();
    }
    tx.commit().unwrap();

    let trade = Process {
        name: "trade".to_string(),
        phase: "main".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(|tick: &mut Tick<'_>| {
            let ids: Vec<_> = tick.entity_ids().take(3).collect();
            let mut random = tick.random("trade");
            let i = random.between(0, 2)? as usize;
            let from = ids[i];
            let to = ids[(i + random.between(1, 2)? as usize) % 3];
            let amount = random.between(1, 3)?;
            let mut tx = tick.begin("trade", Some(from), &[to], &[])?;
            tx.transfer(from, to, "gloop", amount)?;
            tx.add(to, "gloop", random.between(1, 5)?)?;
            tx.commit()?;
            Ok(())
        }),
    };
    let birth = Process {
        name: "birth".to_string(),
        phase: "main".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(|tick: &mut Tick<'_>| {
            let mut random = tick.random("birth");
            if random.fraction() < 0.5 {
                let mut tx = tick.begin("birth", None, &[], &[])?;
                let e = tx.create_entity("Zorp", &[])?;
                tx.add(e, "gloop", random.between(1, 9)?)?;
                tx.commit()?;
            }
            Ok(())
        }),
    };
    let mut sim = Simulation::start(world, single_schedule(vec![trade, birth]), seed).unwrap();
    for _ in 0..20 {
        sim.step().unwrap();
    }
    let world = sim.world();
    let stocks = world
        .entity_ids()
        .map(|e| world.stock(e, "gloop").unwrap())
        .collect();
    let flow = world.stock_flow("gloop").unwrap();
    (stocks, flow, sim.take_events())
}

#[test]
fn a_model_using_random_numbers_repeats_with_one_seed_and_differs_with_another() {
    let first = run_model(17);
    assert_eq!(first, run_model(17));
    let other = run_model(18);
    assert_ne!(first.0, other.0, "stocks");
    assert_ne!(first.1, other.1, "flows");
    assert_ne!(first.2, other.2, "events");
    // The model really does create entities and move stock.
    assert!(first.0.len() > 3);
}

#[test]
fn between_with_slightly_different_limits_gives_slightly_different_numbers() {
    let (_world, ids) = world_with_entities(1_000);
    let parent = Random::new(6, "scale");
    for id in ids {
        let low = parent.for_entity(id).between(1, 100).unwrap();
        let high = parent.for_entity(id).between(1, 101).unwrap();
        assert!(low.abs_diff(high) <= 1, "{id:?}: {low} versus {high}");
    }
}

#[test]
fn split_gives_the_stream_for_a_number_like_for_entity_ignoring_the_parents_draws() {
    // The first two entities of a world are numbers 0 and 1.
    let (_world, a, b) = two_entities();
    let parent = Random::new(5, "herd");

    assert_eq!(two(&mut parent.split(0)), two(&mut parent.for_entity(a)));
    assert_eq!(two(&mut parent.split(1)), two(&mut parent.for_entity(b)));
    assert_ne!(two(&mut parent.split(0)), two(&mut parent.split(1)));

    let mut used = Random::new(5, "herd");
    for _ in 0..10 {
        used.next_u64();
    }
    assert_eq!(two(&mut used.split(7)), two(&mut parent.split(7)));
}
