mod common;
use common::population::{home, person, row, spec};
use econlab_kernel::Value;

#[test]
fn installing_places_homeless_people_in_turn_and_sets_each_households_need_and_hours() {
    // Y = 360. Ages at tick 0: born -7200 is 19 (row 0), born -7201 is exactly 20 (row 20).
    let mut world = spec();
    world.homes = vec![home(0, 0); 3];
    world.people = vec![
        person(0, None),        // age 0: needs 2, works 0
        person(-9000, None),    // 24: needs 3, works 8
        person(-25200, None),   // 69: needs 2, works 0
        person(-7201, Some(0)), // 20: needs 3, works 8; already housed, skipped in the turn
        person(-7200, None),    // 19: needs 2, works 0
        person(-7201, None),    // 20: needs 3, works 8
    ];
    let model = world.start().unwrap();
    let state = model.world();

    // The turn runs over households 0, 1, 2, 0, 1, skipping person 3.
    let lives_in = [0, 1, 2, 0, 0, 1];
    for (number, household) in lives_in.into_iter().enumerate() {
        assert_eq!(
            state.property(world.person_id(number), "home"),
            Ok(Value::Reference(world.household_id(household))),
            "person {number}"
        );
    }
    for (number, (need, hours)) in [(7, 8), (6, 16), (2, 0)].into_iter().enumerate() {
        let id = world.household_id(number);
        assert_eq!(
            state.property(id, "need"),
            Ok(Value::Integer(need)),
            "household {number}"
        );
        assert_eq!(
            state.property(id, "hours"),
            Ok(Value::Integer(hours)),
            "household {number}"
        );
    }

    let settles: Vec<_> = state
        .events()
        .iter()
        .filter(|e| e.info.kind == "settle")
        .collect();
    assert_eq!(settles.len(), 1);
    assert_eq!((settles[0].info.tick, settles[0].info.source), (0, None));
    assert_eq!(state.events().len(), 2); // setup, then settle
}

#[test]
fn each_age_row_applies_from_exactly_its_age_and_each_run_counts_what_changed() {
    // Y = 360. Someone born at b is age a from tick b + a * 360 + 1.
    // Person 0 (born -1) turns 1 at tick 360 and 2 at 720, both on a monthly run.
    // Person 1 (born 0) turns 1 at tick 361 and 2 at 721, between runs.
    let at = |every: &str| {
        let mut world = spec();
        world.every = every.to_string();
        world.rows = vec![row(0, 0, 0, 2, 0), row(1, 0, 0, 3, 8), row(2, 0, 0, 4, 10)];
        world.homes = vec![home(0, 0); 2];
        world.people = vec![person(-1, None), person(0, None)];
        let mut model = world.start().unwrap();
        let mut totals = vec![((2, 0), (2, 0))];
        for _ in 0..1080 {
            model.step().unwrap();
            let read = |number| {
                let id = world.household_id(number);
                let get = |name| match model.world().property(id, name) {
                    Ok(Value::Integer(value)) => value,
                    other => panic!("{other:?}"),
                };
                (get("need"), get("hours"))
            };
            totals.push((read(0), read(1)));
        }
        let mut counts = vec![];
        for tick in 1..=1080 {
            let counted: Vec<_> = model
                .world()
                .events()
                .iter()
                .filter(|e| e.info.tick == tick && e.info.kind == "count")
                .collect();
            assert!(counted.iter().all(|e| e.info.source.is_none()));
            if !counted.is_empty() {
                counts.push((tick, counted.len()));
            }
        }
        (totals, counts)
    };

    let (totals, counts) = at("month");
    assert_eq!(counts, [(360, 1), (390, 1), (720, 1), (750, 1)]);
    for (tick, expected) in [
        (359, ((2, 0), (2, 0))),
        (360, ((3, 8), (2, 0))),
        (389, ((3, 8), (2, 0))),
        (390, ((3, 8), (3, 8))),
        (719, ((3, 8), (3, 8))),
        (720, ((4, 10), (3, 8))),
        (749, ((4, 10), (3, 8))),
        (750, ((4, 10), (4, 10))),
    ] {
        assert_eq!(totals[tick], expected, "monthly, tick {tick}");
    }

    // Once a year, person 1's birthdays wait for the next run, and both change together at 720.
    let (totals, counts) = at("year");
    assert_eq!(counts, [(360, 1), (720, 1), (1080, 1)]);
    for (tick, expected) in [
        (359, ((2, 0), (2, 0))),
        (360, ((3, 8), (2, 0))),
        (719, ((3, 8), (2, 0))),
        (720, ((4, 10), (3, 8))),
        (1079, ((4, 10), (3, 8))),
        (1080, ((4, 10), (4, 10))),
    ] {
        assert_eq!(totals[tick], expected, "yearly, tick {tick}");
    }
}
