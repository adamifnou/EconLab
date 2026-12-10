use econlab_kernel::{
    Calendar, EntityType, Process, Random, Schedule, Simulation, Tick, TransactionInfo, World,
};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn seed_returns_the_seed_given() {
    for seed in [0, 1, 12345, u64::MAX] {
        let schedule = Schedule {
            calendar: Calendar {
                unit: "day".to_string(),
                periods: vec![],
            },
            phases: vec![],
            processes: vec![],
        };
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
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: vec!["main".to_string()],
        processes: vec![
            drawing_process("alpha", &seen),
            drawing_process("beta", &seen),
        ],
    };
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

fn two_entities() -> (World, econlab_kernel::EntityId, econlab_kernel::EntityId) {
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
    let a = tx.create_entity("Zorp", &[]).unwrap();
    let b = tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    (world, a, b)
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
    let schedule = Schedule {
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: vec!["main".to_string()],
        processes: vec![process],
    };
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
    let ids: Vec<_> = (0..N)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    let mut ids = ids.into_iter();
    let parent = Random::new(3, "mean");
    let mean = mean_of(Box::new(move || {
        parent.for_entity(ids.next().unwrap()).fraction()
    }));
    assert!((mean - 0.5).abs() < 0.01, "entity mean {mean}");
}
