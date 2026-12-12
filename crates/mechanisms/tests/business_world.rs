//! `business` with `population`, saved and loaded midway, and run twice from the same seed.

use std::collections::BTreeSet;

use econlab_kernel::{Change, Event, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::business::{MEASURED, adjusting_with_business, with_business};
use common::population::{person, row, spec};
use common::{adjusting_village, everyones_money, issuing, observe, of_type};

/// Twenty years of births and deaths in a village on `adjusting_prices` and `issued_money`
/// (10 a day to the bakery), where households found businesses. `population`'s state is the
/// recipient of both modules.
fn populated(seed: u64) -> Manifest {
    let mut village = with_business(
        issuing(adjusting_village(3, 75, 150), "bakery", 10),
        &MEASURED,
    );
    // `population` brings its own state, which business uses as its recipient too.
    village.entity_types.retain(|t| t.name != "state");
    village.initial.retain(|g| g.entity_type != "state");
    let mut world = spec();
    world.seed = seed;
    world.money = true;
    world.rows = vec![row(0, 0, 1_000, 2, 0), row(20, 10_000, 5_000, 3, 8)];
    world.people = (0..10).map(|n| person(-9000, Some(n))).collect();
    let mut manifest = world.added_to(village);
    manifest.seed = seed;
    manifest
}

/// The change of the money of `id` in an event.
fn gained(event: &Event, id: econlab_kernel::EntityId) -> i64 {
    event
        .changes
        .iter()
        .map(|change| match change {
            Change::Property {
                entity,
                name,
                before: Value::Integer(b),
                after: Value::Integer(a),
            } if *entity == id && name == "money" => a - b,
            _ => 0,
        })
        .sum()
}

#[test]
fn twenty_years_with_births_deaths_issued_money_and_businesses_complete_and_the_recipient_is_accounted_for()
 {
    let mut model = Model::start(populated(1), &catalogue()).unwrap();
    let state = of_type(model.world(), "state")[0];
    let (mut births, mut deaths, mut founded, mut closed) = (0, 0, 0, 0);
    let (mut received, mut issued) = (0, 0);
    let mut kinds = BTreeSet::new();
    for day in 1..=20 * 360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error:?}"));
        for event in model.take_events() {
            let kind = event.info.kind.as_str();
            births += i32::from(kind == "birth");
            deaths += i32::from(kind == "death");
            founded += i32::from(kind == "found");
            closed += i32::from(kind == "close");
            let got = gained(&event, state);
            if got != 0 {
                kinds.insert(event.info.kind.clone());
            }
            received += got;
            if kind == "issue" || kind == "withdraw" {
                issued += event
                    .changes
                    .iter()
                    .map(|change| match change {
                        Change::Property {
                            name,
                            before: Value::Integer(b),
                            after: Value::Integer(a),
                            ..
                        } if name == "money" => a - b,
                        _ => 0,
                    })
                    .sum::<i64>();
            }
        }
        // Money changes only by what `issued_money` made, which is nothing on a day with no bakery.
        assert_eq!(
            everyones_money(model.world()).iter().sum::<i64>(),
            6000 + issued,
            "day {day}"
        );
    }
    assert!(
        births > 0 && deaths > 0 && founded > 0 && closed > 0,
        "{births} {deaths} {founded} {closed}"
    );
    // The recipient holds what it was paid, only by closing, paying and dying out.
    assert_eq!(
        model.world().property(state, "money"),
        Ok(Value::Integer(received))
    );
    let allowed: BTreeSet<_> = ["close", "pay", "death", "leave"]
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(kinds.is_subset(&allowed), "{kinds:?}");
    assert!(
        kinds.contains("close") || kinds.contains("pay"),
        "{kinds:?}"
    );
}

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

fn count(events: &[Event], kind: &str) -> usize {
    events.iter().filter(|e| e.info.kind == kind).count()
}

#[test]
fn a_business_village_saved_and_loaded_midway_matches_an_uninterrupted_run() {
    const SAVE: u64 = 400;
    let manifest = adjusting_with_business(5, 1);
    let expected = days(&manifest, 800);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    let mut before = vec![];
    for _ in 1..=SAVE {
        model.step().unwrap();
        before.extend(model.take_events());
    }
    let mut loaded = Model::load(&model.save().unwrap(), &catalogue()).unwrap();
    assert!(loaded.take_events().is_empty());
    assert_eq!(observe(&loaded), expected[SAVE as usize].0, "loaded");
    let mut after = vec![];
    for day in SAVE + 1..=800 {
        assert_eq!(loaded.step(), Ok(day));
        assert_eq!(observe(&loaded), expected[day as usize].0, "day {day}");
        let taken = loaded.take_events();
        assert_eq!(
            format!("{taken:?}"),
            expected[day as usize].1,
            "events of day {day}"
        );
        after.extend(taken);
    }
    for (when, events) in [("before", &before), ("after", &after)] {
        assert!(count(events, "found") > 0, "no founding {when} the save");
        assert!(count(events, "close") > 0, "no closing {when} the save");
    }
}

#[test]
fn the_same_seed_gives_the_same_run_and_another_seed_a_different_one() {
    let first = days(&adjusting_with_business(5, 1), 400);
    assert_eq!(days(&adjusting_with_business(5, 1), 400), first);
    assert!((2..6).any(|seed| days(&adjusting_with_business(5, seed), 400) != first));
}
