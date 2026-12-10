use econlab_kernel::{Calendar, Process, Random, Schedule, Simulation, Tick, World};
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
