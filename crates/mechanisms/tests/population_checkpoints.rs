//! A saved `population` world carries on as if it had never stopped, and runs are repeatable.

use econlab_kernel::{Change, Event, Status};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::observe;
use common::population::{Spec, home, person, row, spec};

type Observed = (Vec<String>, String);

/// 40 people in 20 households with money and bread, and rates high enough for births, deaths
/// and closed households in every year.
fn world(seed: u64) -> Manifest {
    let mut world: Spec = spec();
    world.seed = seed;
    world.money = true;
    world.rows = vec![row(0, 0, 3_000, 2, 0), row(20, 40_000, 60_000, 3, 8)];
    world.homes = vec![home(101, 7); 20];
    world.people = (0..40).map(|n| person(-9000, Some(n / 2))).collect();
    world.manifest()
}

fn days(manifest: &Manifest, days: u64) -> Vec<Observed> {
    let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
    let mut out = vec![(observe(&model), format!("{:?}", model.take_events()))];
    for day in 1..=days {
        assert_eq!(model.step(), Ok(day));
        out.push((observe(&model), format!("{:?}", model.take_events())));
    }
    out
}

/// Whether the events hold a birth, a death and a household closed with a death.
fn happenings(model: &Model, events: &[Event]) -> (bool, bool, bool) {
    let closed = |event: &Event| {
        event.changes.iter().any(|change| {
            matches!(change, Change::Status { entity, after: Status::Ended, .. }
                if model.world().type_name(*entity) == Ok("household"))
        })
    };
    let of = |kind: &'static str| events.iter().filter(move |e| e.info.kind == kind);
    (
        of("birth").next().is_some(),
        of("death").next().is_some(),
        of("death").any(closed),
    )
}

#[test]
fn a_run_saved_and_loaded_midway_matches_an_uninterrupted_one_every_later_day() {
    let manifest = world(1);
    let expected = days(&manifest, 720);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    let mut before = vec![];
    for day in 1..=360 {
        assert_eq!(model.step(), Ok(day));
        before.extend(model.take_events());
    }
    assert_eq!(
        happenings(&model, &before),
        (true, true, true),
        "before the save"
    );

    let text = model.save().unwrap();
    let mut loaded = Model::load(&text, &catalogue()).unwrap();
    assert!(loaded.take_events().is_empty());
    assert_eq!(observe(&loaded), expected[360].0, "loaded");
    let mut after = vec![];
    for (day, (state, events)) in expected.iter().enumerate().skip(361) {
        assert_eq!(loaded.step(), Ok(day as u64));
        assert_eq!(&observe(&loaded), state, "day {day}");
        let taken = loaded.take_events();
        assert_eq!(&format!("{taken:?}"), events, "events of day {day}");
        after.extend(taken);
    }
    assert_eq!(
        happenings(&loaded, &after),
        (true, true, true),
        "after the save"
    );
}

#[test]
fn the_same_seed_gives_the_same_run_and_another_seed_a_different_one() {
    let first = days(&world(1), 360);
    assert_eq!(days(&world(1), 360), first);
    assert!((2..10).any(|seed| days(&world(seed), 360) != first));
}
