mod common;
use common::population::{home, person, row, spec};
use econlab_kernel::{Change, EntityId, Event, Status, Value};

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

/// The death events, each with the entities it ended.
fn deaths(events: &[Event]) -> Vec<(u64, Option<EntityId>, Vec<EntityId>)> {
    events
        .iter()
        .filter(|e| e.info.kind == "death")
        .map(|e| {
            let ended = e.changes.iter().filter_map(|change| match change {
                Change::Status {
                    entity,
                    before: Status::Active,
                    after: Status::Ended,
                } => Some(*entity),
                _ => None,
            });
            let mut ended: Vec<_> = ended.collect();
            ended.sort();
            (e.info.tick, e.info.source, ended)
        })
        .collect()
}

#[test]
fn people_die_by_chance_and_a_household_without_an_adult_closes_into_the_recipient() {
    // Y = 360, 100 households of one adult aged 24, each holding 7 money and 3 bread.
    let table = |chance: i64, every: &str, ticks: usize| {
        let mut world = spec();
        world.money = true;
        world.every = every.to_string();
        world.rows = vec![row(0, 0, chance, 2, 0)];
        world.homes = vec![home(7, 3); 100];
        world.people = (0..100).map(|number| person(-9000, Some(number))).collect();
        let mut model = world.start().unwrap();
        let mut events = vec![];
        let mut dead_before_the_last_tick = 0;
        for tick in 1..=ticks {
            model.step().unwrap();
            if tick == 359 {
                dead_before_the_last_tick = (0..100)
                    .filter(|&n| model.world().status(world.person_id(n)) == Ok(Status::Ended))
                    .count();
            }
            events.extend(model.take_events());
        }
        (world, model, events, dead_before_the_last_tick)
    };
    let everyone_died =
        |world: &common::population::Spec, model: &econlab_model::Model, events: &[Event]| {
            let found = deaths(events);
            assert_eq!(found.len(), 100);
            for number in 0..100 {
                let (person, household) = (world.person_id(number), world.household_id(number));
                let mine: Vec<_> = found.iter().filter(|d| d.1 == Some(person)).collect();
                assert_eq!(mine.len(), 1, "person {number}");
                assert_eq!(mine[0].2, [household, person], "person {number}");
                assert_eq!(model.world().status(person), Ok(Status::Ended));
                assert_eq!(model.world().status(household), Ok(Status::Ended));
            }
            // With no heirs, the state holds all of it.
            assert_eq!(
                model.world().property(world.state_id(), "money"),
                Ok(Value::Integer(700))
            );
            assert_eq!(model.world().stock(world.state_id(), "bread"), Ok(300));
            found
        };

    // Everyone dies at the one run, and not before.
    let (world, model, events, early) = table(100_000, "year", 400);
    assert_eq!(early, 0);
    assert!(
        everyone_died(&world, &model, &events)
            .iter()
            .all(|d| d.0 == 360)
    );

    // Monthly, the chance rises to 1 by the twelfth run: some die earlier, all by 360.
    let (world, model, events, early) = table(100_000, "month", 400);
    let found = everyone_died(&world, &model, &events);
    assert!(early > 0 && early < 100, "{early}");
    assert!(found.iter().all(|d| d.0 <= 360 && d.0 % 30 == 0));

    // No chance, no death, in two years.
    let (world, model, events, early) = table(0, "month", 720);
    assert_eq!((early, deaths(&events).len()), (0, 0));
    assert_eq!(model.world().status(world.person_id(0)), Ok(Status::Active));
    assert_eq!(
        model.world().property(world.state_id(), "money"),
        Ok(Value::Integer(0))
    );
}

#[test]
fn a_household_with_another_adult_stays_open_holding_what_it_had() {
    // Person 0 (24) is sure to die at tick 360; person 1 (70) is not. Person 2 (24) dies alone.
    let mut world = spec();
    world.money = true;
    world.every = "year".to_string();
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(20, 0, 100_000, 3, 8),
        row(65, 0, 0, 2, 0),
    ];
    world.homes = vec![home(7, 3), home(5, 2)];
    world.people = vec![
        person(-9000, Some(0)),
        person(-25200, Some(0)),
        person(-9000, Some(1)),
    ];
    let mut model = world.start().unwrap();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let status = |id| model.world().status(id);
    assert_eq!(
        deaths(&events),
        [
            (360, Some(world.person_id(0)), vec![world.person_id(0)]),
            (
                360,
                Some(world.person_id(2)),
                vec![world.household_id(1), world.person_id(2)]
            ),
        ]
    );
    assert_eq!(status(world.person_id(1)), Ok(Status::Active));
    assert_eq!(status(world.household_id(0)), Ok(Status::Active));
    let kept = world.household_id(0);
    assert_eq!(model.world().property(kept, "money"), Ok(Value::Integer(7)));
    assert_eq!(model.world().stock(kept, "bread"), Ok(3));
    assert_eq!(model.world().property(kept, "need"), Ok(Value::Integer(2)));
    assert_eq!(
        model.world().property(world.state_id(), "money"),
        Ok(Value::Integer(5))
    );
    assert_eq!(model.world().stock(world.state_id(), "bread"), Ok(2));
}
