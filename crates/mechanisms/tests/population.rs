mod common;
use common::population::{home, person, row, spec};
use econlab_kernel::{EntityId, Event, Status, Value};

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
        let events = model.take_events();
        let mut counts = vec![];
        for tick in 1..=1080 {
            let counted: Vec<_> = events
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

#[test]
fn a_new_adult_leaves_at_the_first_run_only_if_another_adult_stays() {
    // Y = 360, every 30 ticks, adults from 1. Born -331 is 0 at tick 0 and 1 at tick 30, exactly
    // the first run. Born -330 is 1 only at tick 60, the second run. Born -9000 is grown already.
    let mut world = spec();
    world.money = true;
    world.adult_age = 1;
    world.rows = vec![row(0, 0, 0, 2, 0), row(1, 0, 0, 3, 8)];
    world.homes = vec![home(50, 5); 4];
    world.people = vec![
        person(-9000, Some(0)), // 0: adult at home 0
        person(-331, Some(0)),  // 1: leaves at tick 30, as an adult shares the home
        person(-331, Some(1)),  // 2: alone at home 1, so stays
        person(-331, Some(2)),  // 3: with 4 at home 2; the first in order leaves
        person(-331, Some(2)),  // 4: stays, as 3 has gone
        person(-9000, Some(3)), // 5: grown, shares with 6
        person(-9000, Some(3)), // 6
        person(-330, Some(3)),  // 7: becomes an adult at tick 60 and leaves then
    ];
    let mut model = world.start().unwrap();
    let home_of = |model: &econlab_model::Model, number: usize| match model
        .world()
        .property(world.person_id(number), "home")
    {
        Ok(Value::Reference(id)) => id,
        other => panic!("{other:?}"),
    };
    let totals = |model: &econlab_model::Model, id: EntityId| {
        let get = |name| match model.world().property(id, name) {
            Ok(Value::Integer(value)) => value,
            other => panic!("{other:?}"),
        };
        (get("need"), get("hours"))
    };
    let leaves = |events: &[Event], tick: u64| -> Vec<Option<EntityId>> {
        events
            .iter()
            .filter(|e| e.info.tick == tick && e.info.kind == "leave")
            .map(|e| e.info.source)
            .collect()
    };
    let homes: Vec<_> = (0..4).map(|number| world.household_id(number)).collect();

    for _ in 0..29 {
        model.step().unwrap();
    }
    assert_eq!(
        [0, 1, 2, 3].map(|number| totals(&model, homes[number])),
        [(5, 8), (2, 0), (4, 0), (8, 16)]
    );
    model.step().unwrap(); // tick 30
    let mut log = model.take_events();

    let (first, second) = (home_of(&model, 1), home_of(&model, 3));
    assert_eq!(
        leaves(&log, 30),
        [Some(world.person_id(1)), Some(world.person_id(3))]
    );
    assert!(
        first > homes[3] && first < second,
        "new households follow the people in id order"
    );
    for new in [first, second] {
        assert_eq!(model.world().status(new), Ok(Status::Active));
        assert_eq!(model.world().property(new, "money"), Ok(Value::Integer(0)));
        assert_eq!(model.world().stock(new, "bread"), Ok(0));
        assert_eq!(totals(&model, new), (3, 8));
    }
    // Stayers stay; the old households lose the leavers' totals and keep their money.
    assert_eq!(
        [0, 2, 4, 5, 6, 7].map(|number| home_of(&model, number)),
        [homes[0], homes[1], homes[2], homes[3], homes[3], homes[3]]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|number| totals(&model, homes[number])),
        [(3, 8), (3, 8), (3, 8), (8, 16)]
    );
    assert_eq!(
        model.world().property(homes[0], "money"),
        Ok(Value::Integer(50))
    );

    for _ in 30..60 {
        model.step().unwrap(); // tick 60
        log.extend(model.take_events());
    }
    let last = home_of(&model, 7);
    assert_eq!(leaves(&log, 60), [Some(world.person_id(7))]);
    assert!(last > second);
    assert_eq!(totals(&model, last), (3, 8));
    assert_eq!(totals(&model, homes[3]), (6, 16));

    // Nobody leaves again, and those who stayed stay for ever.
    for _ in 60..720 {
        model.step().unwrap();
        log.extend(model.take_events());
    }
    let all: Vec<_> = log.iter().filter(|e| e.info.kind == "leave").collect();
    assert_eq!(all.len(), 3);
    assert_eq!(
        [1, 2, 3, 4, 7].map(|number| home_of(&model, number)),
        [first, homes[1], second, homes[2], last]
    );
}
