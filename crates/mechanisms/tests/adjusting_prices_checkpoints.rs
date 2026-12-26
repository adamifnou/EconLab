//! A saved `adjusting_prices` world carries on as if it had never stopped, and runs are repeatable.

use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::{Day, adjusting_manifest, adjusting_village, issuing, observe, run};

type Observed = (Vec<String>, String);

fn days(manifest: &Manifest, days: u64) -> Vec<Observed> {
    let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
    let mut out = vec![(observe(&model), format!("{:?}", model.take_events()))];
    for day in 1..=days {
        assert_eq!(model.step(), Ok(day));
        out.push((observe(&model), format!("{:?}", model.take_events())));
    }
    out
}

#[test]
fn a_run_saved_and_loaded_after_day_10_matches_an_uninterrupted_one_to_day_30() {
    // A village where prices fall, one where they rise, and one with new money for the bakery.
    let worlds = [
        ("satiated", adjusting_village(3, 75, 150)),
        ("hungry", adjusting_village(5, 75, 150)),
        (
            "issued",
            issuing(adjusting_village(5, 75, 150), "bakery", 60),
        ),
    ];
    for (name, manifest) in worlds {
        let expected = days(&manifest, 30);
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.take_events();
        for day in 1..=10 {
            assert_eq!(model.step(), Ok(day), "{name}");
        }
        let text = model.save().unwrap();
        let mut loaded = Model::load(&text, &catalogue()).unwrap();
        assert!(loaded.take_events().is_empty(), "{name}");
        assert_eq!(observe(&loaded), expected[10].0, "{name}: loaded");
        for (day, (state, events)) in expected.iter().enumerate().skip(11) {
            assert_eq!(loaded.step(), Ok(day as u64), "{name}");
            assert_eq!(&observe(&loaded), state, "{name}: day {day}");
            assert_eq!(
                &format!("{:?}", loaded.take_events()),
                events,
                "{name}: events of day {day}"
            );
        }
    }
}

fn outcome(manifest: Manifest) -> (String, Vec<String>) {
    let day: Day = run(manifest);
    (format!("{:?}", day.events), observe(&day.model))
}

#[test]
fn a_shortage_runs_the_same_for_the_same_seed_and_differently_for_another_in_both_markets() {
    let goods =
        |seed| adjusting_manifest((5, 5), seed, &[(3, 30, 0, 1); 4], &[(0, 5, 2), (0, 4, 2)]);
    let labour = |seed| {
        adjusting_manifest(
            (5, 5),
            seed,
            &[(0, 0, 3, 1), (0, 0, 5, 1), (0, 0, 7, 1), (0, 0, 6, 1)],
            &[(8, 0, 1), (7, 0, 1)],
        )
    };
    for build in [&goods as &dyn Fn(u64) -> Manifest, &labour] {
        let first = outcome(build(1));
        assert_eq!(outcome(build(1)), first);
        assert!((2..40).any(|seed| outcome(build(seed)) != first));
    }
}

#[test]
fn a_run_saved_on_tick_10_of_a_search_month_matches_an_uninterrupted_one_through_ticks_22_and_43() {
    // Five households whose known bakeries have no bread, so their links' shortfall sums grow,
    // and quantity search at 500,000 ppm once a month, on ticks 22 and 43.
    let modules = common::market_modules();
    let mut moved_on_22 = 0;
    for seed in 0..4 {
        let manifest = common::monthly::monthly_search(5, [0, 0, 100, 100], 500_000, seed);
        let mut whole = Model::start(manifest.clone(), &modules).unwrap();
        let sellers = |model: &Model| -> Vec<String> {
            let world = model.world();
            common::of_type(world, "link")
                .into_iter()
                .map(|link| format!("{:?}", world.property(link, "seller")))
                .collect()
        };
        let (mut seen, mut linked) = (vec![], vec![]);
        for _ in 0..43 {
            whole.step().unwrap();
            seen.push(observe(&whole));
            linked.push(sellers(&whole));
        }
        let mut broken = Model::start(manifest, &modules).unwrap();
        broken.step_days(10);
        let mut resumed = Model::load(&broken.save().unwrap(), &modules).unwrap();
        // The half-month sums are in the saved state, and nothing else differs.
        assert_eq!(observe(&resumed), seen[9], "seed {seed}: resumed");
        for tick in 11..=43 {
            resumed.step().unwrap();
            assert_eq!(
                observe(&resumed),
                seen[tick - 1],
                "seed {seed}: tick {tick}"
            );
        }
        moved_on_22 += usize::from(linked[20] != linked[21]);
    }
    assert!(moved_on_22 > 0, "tick 22 moved no link");
}
