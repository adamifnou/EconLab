//! Everyone dead, inactive people, amounts too large, and deaths and leavings within one run.

use econlab_kernel::{Change, Event, Period, Status, StepError, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::population::{Spec, home, id, person, row, spec};
use common::{daily, module, uses};

/// The model of a spec, with its manifest as it stands.
fn start(manifest: Manifest) -> Result<Model, ManifestError> {
    Model::start(manifest, &catalogue())
}

fn held(model: &Model, who: econlab_kernel::EntityId) -> (Value, i64) {
    let world = model.world();
    (
        world.property(who, "money").unwrap(),
        world.stock(who, "bread").unwrap(),
    )
}

#[test]
fn when_everyone_dies_the_days_still_complete_and_the_recipient_holds_everything() {
    let mut world = spec();
    world.money = true;
    world.every = "year".to_string();
    world.rows = vec![row(0, 0, 100_000, 2, 0)];
    world.homes = vec![home(101, 7); 5];
    world.people = (0..10).map(|n| person(-9000, Some(n / 2))).collect();
    let mut model = world.start().unwrap();
    for day in 1..=1080 {
        assert_eq!(model.step(), Ok(day));
    }
    assert_eq!(held(&model, world.state_id()), (Value::Integer(505), 35));
    for number in 0..5 {
        assert_eq!(
            model.world().status(world.household_id(number)),
            Ok(Status::Ended)
        );
        assert_eq!(
            held(&model, world.household_id(number)),
            (Value::Integer(0), 0)
        );
    }
}

const SLEEPER: u64 = 8; // person 1, aged 30
const PARENT: u64 = 10; // person 3, aged 40

fn pause(tick: &mut econlab_kernel::Tick<'_>) -> common::Installed {
    let status = match tick.number() {
        359 => Status::Inactive,
        361 => Status::Active,
        _ => return Ok(()),
    };
    let mut tx = tick.begin("pause", None, &[], &[])?;
    for who in [SLEEPER, PARENT] {
        tx.set_status(id(who), status)?;
    }
    tx.commit()?;
    Ok(())
}

fn install_pause(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("pause", "demographics", pause));
    Ok(())
}

#[test]
fn inactive_people_keep_their_place_and_are_not_counted_born_to_or_killed_until_they_return() {
    // Rows: aged 20 to 39 certain death; 40 to 49 certain births; 50 and over safe.
    let mut world: Spec = spec();
    world.every = "year".to_string();
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(20, 0, 100_000, 3, 8),
        row(40, 100_000, 0, 4, 10),
        row(50, 0, 0, 5, 12),
    ];
    world.homes = vec![home(0, 0); 2];
    // Person 1 (30) and person 3 (40) are the ones paused, each sharing with one aged 60.
    world.people = vec![
        person(-21_600, Some(0)),
        person(-10_800, Some(0)),
        person(-21_600, Some(1)),
        person(-14_400, Some(1)),
    ];
    assert_eq!(world.person_number(1), SLEEPER);
    assert_eq!(world.person_number(3), PARENT);
    let mut manifest = world.manifest();
    manifest.modules.insert(0, uses("pause"));
    let mut modules = catalogue();
    modules.push(module("pause", vec![], vec![], vec![], install_pause));
    let mut model = Model::start(manifest, &modules).unwrap();
    let totals = |model: &Model, number| {
        let get = |name| {
            model
                .world()
                .property(world.household_id(number), name)
                .unwrap()
        };
        (get("need"), get("hours"))
    };
    assert_eq!(totals(&model, 0), (Value::Integer(8), Value::Integer(20)));
    model.take_events();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let events = model.take_events();
    assert!(
        events
            .iter()
            .all(|e| e.info.kind != "death" && e.info.kind != "birth")
    );
    for number in [1, 3] {
        assert_eq!(
            model.world().status(id(world.person_number(number))),
            Ok(Status::Inactive)
        );
    }
    for (home, person) in [(0, 1), (1, 3)] {
        assert_eq!(
            model
                .world()
                .property(id(world.person_number(person)), "home"),
            Ok(Value::Reference(world.household_id(home)))
        );
        // Only the one aged 60 is counted.
        assert_eq!(
            totals(&model, home),
            (Value::Integer(5), Value::Integer(12))
        );
    }

    // Back from tick 361, they face the next run: the 31-year-old dies, the 41-year-old gives birth.
    for _ in 360..720 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let of = |kind: &str| -> Vec<_> {
        events
            .iter()
            .filter(|e| e.info.kind == kind)
            .map(|e| e.info.source)
            .collect()
    };
    assert_eq!(of("death"), [Some(id(SLEEPER))]);
    assert_eq!(of("birth"), [Some(id(PARENT))]);
}

#[test]
fn two_adults_of_one_household_dying_in_one_run_close_it_with_the_second_death() {
    let mut world: Spec = spec();
    world.money = true;
    world.every = "year".to_string();
    world.rows = vec![row(0, 0, 100_000, 2, 0)];
    world.homes = vec![home(101, 7)];
    world.people = vec![person(-9000, Some(0)), person(-9000, Some(0))];
    let mut model = world.start().unwrap();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let ended = |event: &Event| -> Vec<_> {
        event
            .changes
            .iter()
            .filter_map(|c| match c {
                Change::Status {
                    entity,
                    after: Status::Ended,
                    ..
                } => Some(*entity),
                _ => None,
            })
            .collect()
    };
    let deaths: Vec<_> = events.iter().filter(|e| e.info.kind == "death").collect();
    assert_eq!(deaths.len(), 2);
    assert_eq!(ended(deaths[0]), [world.person_id(0)]);
    assert!(ended(deaths[1]).contains(&world.household_id(0)));
    assert_eq!(held(&model, world.state_id()), (Value::Integer(101), 7));
}

#[test]
fn a_new_adult_who_leaves_and_then_dies_in_the_same_run_closes_the_household_it_founded() {
    let mut world: Spec = spec();
    world.money = true;
    world.every = "year".to_string();
    // Aged 20 to 49 certain death; the grown parent, 60, is safe.
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(20, 0, 100_000, 3, 8),
        row(50, 0, 0, 5, 12),
    ];
    world.homes = vec![home(101, 7)];
    world.people = vec![person(-21_600, Some(0)), person(-7_200, Some(0))];
    let mut model = world.start().unwrap();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let child = world.person_id(1);
    let of = |kind: &str| {
        events
            .iter()
            .position(|e| e.info.kind == kind && e.info.source == Some(child))
    };
    let (left, died) = (of("leave").unwrap(), of("death").unwrap());
    assert!(left < died);
    let founded = match model.world().property(child, "home") {
        Ok(Value::Reference(founded)) => founded,
        other => panic!("{other:?}"),
    };
    assert_ne!(founded, world.household_id(0));
    assert_eq!(model.world().status(founded), Ok(Status::Ended));
    assert_eq!(
        model.world().status(world.household_id(0)),
        Ok(Status::Active)
    );
    assert_eq!(
        held(&model, world.household_id(0)),
        (Value::Integer(101), 7)
    );
    assert_eq!(held(&model, world.state_id()), (Value::Integer(0), 0));
}

/// Steps up to `days` and returns the first failure, or none.
fn first_failure(manifest: Manifest, days: u64) -> Option<String> {
    match start(manifest) {
        Err(error) => Some(format!("{error:?}")),
        Ok(mut model) => (0..days).find_map(|_| model.step().err().map(|e| format!("{e:?}"))),
    }
}

#[test]
fn totals_near_the_largest_whole_number_work_and_one_past_stops_with_an_error() {
    // Two people in one household, each needing half the largest number (rounded down): fits.
    let big = |need: i64| {
        let mut world: Spec = spec();
        world.rows = vec![row(0, 0, 0, need, 0)];
        world.homes = vec![home(0, 0)];
        world.people = vec![person(-9000, Some(0)), person(-9000, Some(0))];
        world.manifest()
    };
    assert_eq!(first_failure(big(i64::MAX / 2), 400), None);
    assert!(matches!(
        start(big(i64::MAX / 2 + 1)),
        Err(ManifestError::Install { .. })
    ));

    // The same at a run: two children whose row, from age 1, needs too much.
    let mut world: Spec = spec();
    world.every = "year".to_string();
    world.rows = vec![row(0, 0, 0, 1, 0), row(1, 0, 0, i64::MAX / 2 + 1, 0)];
    world.homes = vec![home(0, 0)];
    world.people = vec![person(-1, Some(0)), person(-1, Some(0))];
    let mut model = world.start().unwrap();
    let error = (0..360).find_map(|_| model.step().err());
    assert!(
        matches!(error, Some(StepError::Process { tick: 360, .. })),
        "{error:?}"
    );

    // What the recipient holds: the largest number fits, one more does not.
    for (extra, fits) in [(100, true), (101, false)] {
        let mut world: Spec = spec();
        world.money = true;
        world.every = "year".to_string();
        world.rows = vec![row(0, 0, 100_000, 2, 0)];
        world.homes = vec![home(extra, 0)];
        world.state = home(i64::MAX - 100, 0);
        world.people = vec![person(-9000, Some(0))];
        let mut model = world.start().unwrap();
        let outcome = (0..360).find_map(|_| model.step().err());
        if fits {
            assert_eq!(outcome, None);
            assert_eq!(held(&model, world.state_id()).0, Value::Integer(i64::MAX));
        } else {
            assert!(
                matches!(outcome, Some(StepError::Process { tick: 360, .. })),
                "{outcome:?}"
            );
        }
    }
}

#[test]
fn a_birth_tick_near_the_smallest_whole_number_or_too_many_runs_a_year_stop_with_an_error() {
    for born in [i64::MIN, i64::MIN + 1, i64::MIN / 2] {
        let mut world: Spec = spec();
        world.every = "year".to_string();
        world.rows = vec![row(0, 0, 0, 2, 0)];
        world.homes = vec![home(0, 0)];
        world.people = vec![person(born, Some(0))];
        let failure = first_failure(world.manifest(), 720);
        // It may refuse at install or at the first run, but never panics or wraps silently.
        assert!(
            failure.is_some() || born == i64::MIN / 2,
            "born {born}: {failure:?}"
        );
    }

    // n * 100,000 would pass the largest whole number: a year of 2^62 days, run every day.
    let mut world: Spec = spec();
    world.every = "day".to_string();
    world.rows = vec![row(0, 0, 0, 2, 0)];
    world.homes = vec![home(0, 0)];
    world.people = vec![person(-9000, Some(0))];
    let mut manifest = world.manifest();
    manifest.calendar.periods = vec![Period {
        name: "year".to_string(),
        ticks: 1 << 62,
    }];
    let failure = first_failure(manifest, 3);
    assert!(failure.is_some(), "{failure:?}");
}

/// Pauses the person with this identifier over tick 360, so the run at tick 360 passes them by.
fn pause_one(tick: &mut econlab_kernel::Tick<'_>, who: u64) -> common::Installed {
    let status = match tick.number() {
        359 => Status::Inactive,
        361 => Status::Active,
        _ => return Ok(()),
    };
    let mut tx = tick.begin("pause", None, &[], &[])?;
    tx.set_status(id(who), status)?;
    tx.commit()?;
    Ok(())
}

fn pause_seven(tick: &mut econlab_kernel::Tick<'_>) -> common::Installed {
    pause_one(tick, 7)
}

fn pause_eight(tick: &mut econlab_kernel::Tick<'_>) -> common::Installed {
    pause_one(tick, 8)
}

fn install_pause_seven(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("pause", "demographics", pause_seven));
    Ok(())
}

fn install_pause_eight(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("pause", "demographics", pause_eight));
    Ok(())
}

#[test]
fn an_inactive_member_moves_out_with_the_last_adult_dying_or_stays_when_there_is_nowhere_to_go() {
    // Rows: under 40 safe; 40 to 42 certain births; 43 to 49 certain death; 50 and over certain death.
    let rows = vec![
        row(0, 0, 0, 2, 0),
        row(40, 100_000, 0, 4, 10),
        row(43, 0, 100_000, 4, 10),
        row(50, 0, 100_000, 5, 12),
    ];
    let run = |homes: usize, install: fn(&mut econlab_model::Setup<'_>) -> common::Installed| {
        let mut world: Spec = spec();
        world.money = true;
        world.every = "year".to_string();
        world.rows = rows.clone();
        world.homes = vec![home(101, 7); homes];
        // The adult, 60, dies in the run at tick 360; the other, 40, is paused then.
        world.people = vec![person(-21_600, Some(0)), person(-14_400, Some(0))];
        if homes == 2 {
            // Someone safe, 30, lives in the other household.
            world.people.push(person(-10_800, Some(1)));
        }
        let mut manifest = world.manifest();
        manifest.modules.insert(0, uses("pause"));
        let mut modules = catalogue();
        modules.push(module("pause", vec![], vec![], vec![], install));
        (world.clone(), Model::start(manifest, &modules).unwrap())
    };
    let sleeper = |world: &Spec| world.person_id(1);

    // Another household: the sleeper moves there in the death event, and later lives on.
    let (world, mut model) = run(2, install_pause_eight);
    assert_eq!(world.person_number(1), 8);
    model.take_events();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let death = events
        .iter()
        .find(|e| e.info.kind == "death" && e.info.source == Some(world.person_id(0)))
        .unwrap();
    assert!(death.changes.iter().any(|c| matches!(c,
        Change::Property { entity, name, after, .. }
            if *entity == sleeper(&world)
                && name == "home"
                && *after == Value::Reference(world.household_id(1)))));
    assert_eq!(
        model.world().status(world.household_id(0)),
        Ok(Status::Ended)
    );
    assert_eq!(
        model.world().property(sleeper(&world), "home"),
        Ok(Value::Reference(world.household_id(1)))
    );
    // Back at tick 361: a birth at tick 720 and a death at tick 1080, with no error.
    for _ in 360..1200 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let of = |kind: &str| {
        events
            .iter()
            .filter(|e| e.info.kind == kind && e.info.source == Some(sleeper(&world)))
            .count()
    };
    assert_eq!((of("birth"), of("death")), (1, 1));

    // No other household: it stays open with its money and bread, and the sleeper stays in it.
    let (world, mut model) = run(1, install_pause_seven);
    assert_eq!(world.person_number(1), 7);
    for _ in 0..360 {
        model.step().unwrap();
    }
    assert_eq!(
        model.world().status(world.household_id(0)),
        Ok(Status::Active)
    );
    assert_eq!(
        held(&model, world.household_id(0)),
        (Value::Integer(101), 7)
    );
    assert_eq!(
        model.world().property(sleeper(&world), "home"),
        Ok(Value::Reference(world.household_id(0)))
    );
}
