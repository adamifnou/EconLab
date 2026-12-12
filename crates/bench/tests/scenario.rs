//! The benchmark scenario `growth_village(people)` starts, runs 30 days with every check
//! passing, and is deterministic.
//!
//! `Model::step` closes each tick with the physical (stock) and financial checks and the
//! registered invariants, and returns an error if any fails, so every `step().unwrap()`
//! here is a passing check for that day.

use econlab_bench::growth_village;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

const DAYS: u64 = 30;

fn run(people: usize) -> Model {
    let mut model = Model::start(growth_village(people), &catalogue())
        .unwrap_or_else(|error| panic!("{people} people must start: {error}"));
    for day in 1..=DAYS {
        let tick = model
            .step()
            .unwrap_or_else(|error| panic!("{people} people, day {day}: {error}"));
        assert_eq!(tick, day);
        model.take_events();
    }
    model
}

#[test]
fn growth_village_starts_runs_30_days_and_is_deterministic() {
    for people in [100, 1_000] {
        assert_eq!(run(people).tick(), DAYS);
    }

    let first = run(100).save().unwrap();
    let second = run(100).save().unwrap();
    assert_eq!(first, second, "same seed must give identical checkpoints");
}
