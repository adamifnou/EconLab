use econlab_kernel::{Calendar, Random, Schedule, Simulation, World};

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
