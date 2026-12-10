use econlab_kernel::{Calendar, Schedule, Simulation, World};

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
