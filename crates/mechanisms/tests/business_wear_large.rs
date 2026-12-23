//! `business` wear above the per-unit limit (10,000 units), where it skips ahead: keyed per
//! business, capital conserved, deterministic, and the same after a save and load.

use econlab_kernel::{Change, EntityId};
use econlab_model::{Manifest, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest, wearing};
use common::{market_modules, observe};

const CAPITAL: i64 = 1_000_000;
const DAYS: u64 = 5;

const PLAN: Plan = Plan {
    hours_per_capital: 2,
    labour_per_capital: 2,
    invest: 0,
};

/// One household (entity 0), one bakery (1) holding a million capital, one state, wear 50.
fn world() -> Manifest {
    let bakery = Bakery {
        money: 0,
        bread: 0,
        capital: CAPITAL,
    };
    wearing(business_manifest(&PLAN, &bakery), 50, 7)
}

/// The same world with a second bakery (entity 3, after the state) holding half as much.
fn with_a_second_bakery() -> Manifest {
    let mut manifest = world();
    let mut second = manifest.initial[1].clone();
    second.stocks = vec![("capital".to_string(), CAPITAL / 2)];
    manifest.initial.push(second);
    manifest
}

fn start(manifest: Manifest) -> Model {
    Model::start(manifest, &market_modules()).unwrap()
}

fn bakery(model: &Model, n: usize) -> EntityId {
    model.world().living("bakery").nth(n).unwrap()
}

/// Capital removed from the bakery by wear events this day.
fn worn(model: &mut Model, bakery: EntityId) -> i64 {
    model
        .take_events()
        .iter()
        .filter(|e| e.info.kind == "wear" && e.info.source == Some(bakery))
        .flat_map(|e| e.changes.iter())
        .map(|change| match change {
            Change::Removed {
                resource, amount, ..
            } if resource == "capital" => *amount,
            _ => 0,
        })
        .sum()
}

#[test]
fn adding_a_second_business_does_not_change_the_first_ones_wear() {
    let mut alone = start(world());
    let mut together = start(with_a_second_bakery());
    let (first, second) = (bakery(&alone, 0), bakery(&together, 1));
    assert_eq!(first, bakery(&together, 0));
    for day in 1..=DAYS {
        alone.step().unwrap();
        together.step().unwrap();
        let left = alone.world().stock(first, "capital").unwrap();
        assert!(left < CAPITAL, "day {day}: nothing wore out");
        assert_eq!(
            together.world().stock(first, "capital"),
            Ok(left),
            "day {day}"
        );
    }
    let other = together.world().stock(second, "capital").unwrap();
    assert!(
        other < CAPITAL / 2,
        "the second bakery's capital never wore"
    );
}

#[test]
fn capital_lost_each_day_is_exactly_what_the_wear_event_records_and_runs_repeat() {
    let run = || {
        let mut model = start(world());
        let bakery = bakery(&model, 0);
        let mut seen = vec![];
        for day in 1..=DAYS {
            let before = model.world().stock(bakery, "capital").unwrap();
            model.step().unwrap();
            let after = model.world().stock(bakery, "capital").unwrap();
            let lost = worn(&mut model, bakery);
            assert!(lost > 0, "day {day}: nothing wore out");
            assert_eq!(after, before - lost, "day {day}");
            assert!((0..=CAPITAL).contains(&after), "day {day}: {after}");
            seen.push((after, lost));
        }
        seen
    };
    assert_eq!(run(), run());
}

#[test]
fn saving_and_loading_midway_matches_an_uninterrupted_run() {
    let mut whole = start(world());
    let mut expected = vec![];
    for _ in 1..=DAYS {
        whole.step().unwrap();
        expected.push((observe(&whole), format!("{:?}", whole.take_events())));
    }

    let mut model = start(world());
    for day in 1..=2 {
        model.step().unwrap();
        assert_eq!(observe(&model), expected[day - 1].0, "day {day}");
        model.take_events();
    }
    let text = model.save().unwrap();
    let mut loaded = Model::load(&text, &market_modules()).unwrap();
    for day in 3..=DAYS as usize {
        loaded.step().unwrap();
        assert_eq!(observe(&loaded), expected[day - 1].0, "day {day}");
        assert_eq!(
            format!("{:?}", loaded.take_events()),
            expected[day - 1].1,
            "day {day}"
        );
    }
}
