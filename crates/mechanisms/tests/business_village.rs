//! What the village shows with `business` (ticket 16): growth, shrinking, closing, founding,
//! a stalled village restarting, and a world where `business` changes nothing.

use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Manifest, Model};

mod common;
use common::business::{Terms, adjusting_with_business, with_business};
use common::{adjusting_village, of_type};

const DAYS: i64 = 5 * 365;

/// What happened in each day of a run: the number of events of each kind.
fn run(manifest: Manifest, days: i64) -> Vec<std::collections::BTreeMap<String, usize>> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    (0..days)
        .map(|_| {
            model.step().unwrap();
            let mut today = std::collections::BTreeMap::new();
            for event in model.take_events() {
                *today.entry(event.info.kind).or_insert(0) += 1;
            }
            today
        })
        .collect()
}

fn total(days: &[std::collections::BTreeMap<String, usize>], kind: &str) -> usize {
    days.iter()
        .map(|day| day.get(kind).copied().unwrap_or(0))
        .sum()
}

/// Whether anything was produced in the last 30 days.
fn producing(days: &[std::collections::BTreeMap<String, usize>]) -> bool {
    total(&days[days.len() - 30..], "produce") > 0
}

#[test]
fn row_1_every_seed_has_a_founding_a_growth_a_shrink_and_a_closing() {
    // Shrinking is observed as a `wear` event, growth as a `build`.
    for seed in 1..=5 {
        let days = run(adjusting_with_business(5, seed), DAYS);
        let seen: Vec<_> = ["found", "build", "wear", "close"]
            .iter()
            .map(|kind| total(&days, kind))
            .collect();
        assert!(
            seen.iter().all(|n| *n >= 1),
            "seed {seed}: found, build, wear, close {seen:?}"
        );
    }
}

#[test]
fn row_2_business_restarts_a_village_that_stops_for_good() {
    // Each eats 4. Of the seeds 1 to 10 that stop for good without `business`, at least 9
    // are producing in their last 30 days with it.
    let (mut stopped, mut restarted) = (0, 0);
    for seed in 1..=10 {
        let mut alone = adjusting_village(4, 75, 150);
        alone.seed = seed;
        if producing(&run(alone, DAYS)) {
            continue;
        }
        stopped += 1;
        restarted += usize::from(producing(&run(adjusting_with_business(4, seed), DAYS)));
    }
    assert!(
        stopped >= 9,
        "only {stopped} of 10 seeds stop without business"
    );
    assert!(
        restarted >= 9,
        "{restarted} of {stopped} stalled seeds are producing again"
    );
}

#[test]
fn row_3_business_that_cannot_act_changes_nothing_in_a_year() {
    let terms = Terms {
        invest: 0,
        wear: 0,
        founding: 0,
        keep_per_hour: 1,
        capital: 20,
    };
    for seed in 1..=3 {
        let mut plain = money_village();
        plain.seed = seed;
        let mut with = with_business(plain.clone(), &terms);
        with.seed = seed;
        let (mut plain, mut with) = (
            Model::start(plain, &catalogue()).unwrap(),
            Model::start(with, &catalogue()).unwrap(),
        );
        let ids: Vec<_> = of_type(plain.world(), "household")
            .into_iter()
            .chain(of_type(plain.world(), "bakery"))
            .collect();
        for day in 1..=365 {
            plain.step().unwrap();
            with.step().unwrap();
            let (a, b) = (plain.world(), with.world());
            for id in &ids {
                let label = format!("seed {seed}, day {day}, {id:?}");
                for property in ["money", "wanted", "unmet"] {
                    assert_eq!(
                        a.property(*id, property),
                        b.property(*id, property),
                        "{label} {property}"
                    );
                }
                for resource in ["bread", "labour"] {
                    assert_eq!(
                        a.stock(*id, resource),
                        b.stock(*id, resource),
                        "{label} {resource}"
                    );
                }
            }
        }
    }
}
