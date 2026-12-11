mod common;
use common::population::{Spec, child, home, id, person, row, spec};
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

thread_local! {
    /// What the probe drew for births, by (tick, entity, runs a year).
    static BIRTHS: std::cell::RefCell<std::collections::BTreeMap<(u64, u64, i64), i64>> =
        Default::default();

    /// What the probe drew, by (stream, entity, heirs).
    static DRAWN: std::cell::RefCell<std::collections::BTreeMap<(&'static str, u64, i64), i64>> =
        Default::default();
}

fn install_probe(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("life", "demographics", |tick| {
        if tick.number() % 30 == 0 {
            for entity in 0..64 {
                for runs in [1, 12] {
                    let draw = tick
                        .random("birth")
                        .for_entity(id(entity))
                        .between(0, runs * 100_000 - 1)?;
                    BIRTHS.with(|b| b.borrow_mut().insert((tick.number(), entity, runs), draw));
                }
            }
        }
        if tick.number() == 360 {
            for stream in ["money", "goods", "orphans"] {
                for entity in 0..64 {
                    for heirs in 1..=5 {
                        let draw = tick
                            .random(stream)
                            .for_entity(id(entity))
                            .between(0, heirs - 1)?;
                        DRAWN.with(|d| d.borrow_mut().insert((stream, entity, heirs), draw));
                    }
                }
            }
        }
        Ok(())
    }));
    Ok(())
}

/// The draw the module's process "population/life" makes at tick 360 in this seed's world: a
/// probe module of the same id and process name draws from the same stream.
fn drawn(world: &Spec, stream: &'static str, entity: u64, heirs: i64) -> i64 {
    let probe = common::module(
        "population",
        vec![econlab_model::Category::Demographics],
        vec![],
        vec![],
        install_probe,
    );
    let mut manifest = world.manifest(); // with the world's seed
    manifest.modules[0].parameters.clear();
    let mut model = econlab_model::Model::start(manifest, &[probe]).unwrap();
    for _ in 0..360 {
        model.step().unwrap();
    }
    DRAWN.with(|d| d.borrow()[&(stream, entity, heirs)])
}

/// Four age rows: nobody dies under 25; from 25 up to 49, certain death at a run; 50 to 99, safe;
/// 100 and over, certain death.
fn mortal() -> Spec {
    let mut world = spec();
    world.money = true;
    world.every = "year".to_string();
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(25, 0, 100_000, 2, 0),
        row(50, 0, 0, 2, 0),
        row(100, 0, 100_000, 2, 0),
    ];
    world
}

const DEAD: i64 = -36_000; // 101 at tick 360: dies then
const SAFE: i64 = -20_000; // 56: lives

fn held(model: &econlab_model::Model, id: EntityId) -> (i64, i64) {
    match (
        model.world().property(id, "money"),
        model.world().stock(id, "bread"),
    ) {
        (Ok(Value::Integer(money)), Ok(bread)) => (money, bread),
        other => panic!("{other:?}"),
    }
}

#[test]
fn what_the_dead_held_goes_to_the_first_group_of_living_heirs() {
    // Household 0 holds 100 money and 7 bread and has the dead person in
    // it; every other household holds nothing but an unrelated person. `gets` is who ends up with it all: a household, or the
    // state if None.
    let cases: [(&str, Vec<_>, Option<usize>); 6] = [
        ("no relatives", vec![person(DEAD, Some(0))], None),
        (
            "a sibling and a parent elsewhere",
            vec![
                person(SAFE, Some(1)),
                child(DEAD, Some(0), 0),
                child(SAFE, Some(2), 0),
            ],
            Some(2),
        ),
        (
            "a parent elsewhere",
            vec![person(SAFE, Some(1)), child(DEAD, Some(0), 0)],
            Some(1),
        ),
        (
            "a grown child, a sibling and a parent elsewhere",
            vec![
                person(SAFE, Some(1)),
                child(DEAD, Some(0), 0),
                child(SAFE, Some(2), 0),
                child(SAFE, Some(3), 1),
            ],
            Some(3),
        ),
        (
            "two grown children in one household",
            vec![
                person(DEAD, Some(0)),
                child(SAFE, Some(1), 0),
                child(SAFE, Some(1), 0),
            ],
            Some(1),
        ),
        (
            // Person 3 dies at the first run, leaving household 1 closed. At the second, person 1
            // dies; the ended child gets nothing, so the sibling's household 3 does.
            "an ended child and a sibling",
            vec![
                person(SAFE, Some(2)),
                child(-35_640, Some(0), 0),
                child(SAFE, Some(3), 0),
                child(-9000, Some(1), 1),
            ],
            Some(3),
        ),
    ];
    for (name, people, gets) in cases {
        let ticks = if name.starts_with("an ended") {
            720
        } else {
            360
        };
        let mut world = mortal();
        world.homes = vec![home(0, 0); 4];
        world.homes[0] = home(100, 7);
        world.people = people;
        // Every household needs somebody living in it: an unrelated safe person.
        for number in 0..4 {
            if world.people.iter().all(|who| who.home != Some(number)) {
                world.people.push(person(SAFE, Some(number)));
            }
        }
        let mut model = world.start().unwrap();
        for _ in 0..ticks {
            model.step().unwrap();
        }
        let holders = [0, 1, 2, 3].map(|n| world.household_id(n));
        let receiver = gets.map_or(world.state_id(), |n| world.household_id(n));
        for holder in holders.into_iter().chain([world.state_id()]) {
            let expected = if holder == receiver { (100, 7) } else { (0, 0) };
            assert_eq!(held(&model, holder), expected, "{name}");
        }
    }
}

#[test]
fn two_heirs_in_different_households_share_by_the_draws_of_the_sharing_rule() {
    // The dead person (person 0) holds 101 money and 7 bread; children 1 and 2 live elsewhere.
    let mut shares = [
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    ];
    for seed in 1..=16 {
        let mut world = mortal();
        world.homes = vec![home(101, 7), home(0, 0), home(0, 0)];
        world.people = vec![
            person(DEAD, Some(0)),
            child(SAFE, Some(1), 0),
            child(SAFE, Some(2), 0),
        ];
        world.seed = seed;
        let mut model = world.start().unwrap();
        for _ in 0..360 {
            model.step().unwrap();
        }
        // Wants of 1 each, so the first heir gets floor((A + u) / 2) - floor(u / 2).
        let first = |amount: i64, u: i64| (amount + u) / 2 - u / 2;
        let dead = (world.homes.len() + world.rows.len() + 1) as u64; // person 0's identifier
        let u_money = drawn(&world, "money", dead, 2);
        let u_goods = drawn(&world, "goods", dead, 2);
        let (money, bread) = (first(101, u_money), first(7, u_goods));
        assert_eq!(
            held(&model, world.household_id(1)),
            (money, bread),
            "seed {seed}"
        );
        assert_eq!(
            held(&model, world.household_id(2)),
            (101 - money, 7 - bread),
            "seed {seed}"
        );
        assert_eq!(held(&model, world.state_id()), (0, 0));
        shares[0].insert(money);
        shares[1].insert(bread);
    }
    assert_eq!(shares[0].len(), 2, "money rounds both ways over the seeds");
    assert_eq!(shares[1].len(), 2, "bread rounds both ways over the seeds");
}

/// Rows for the children tests: 0 safe (needs 2), 50 safe (needs 4, works 10), 25 and 100 deadly.
fn with_children() -> Spec {
    let mut world = mortal();
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(25, 0, 100_000, 3, 8),
        row(50, 0, 0, 4, 10),
        row(100, 0, 100_000, 3, 8),
    ];
    world
}

fn home_of(model: &econlab_model::Model, id: EntityId) -> Value {
    model.world().property(id, "home").unwrap()
}

fn totals(model: &econlab_model::Model, id: EntityId) -> (Value, Value) {
    let get = |name| model.world().property(id, name).unwrap();
    (get("need"), get("hours"))
}

fn whole_pair(need: i64, hours: i64) -> (Value, Value) {
    (Value::Integer(need), Value::Integer(hours))
}

#[test]
fn children_left_behind_move_to_the_oldest_grown_child_and_inherit_with_the_others() {
    // Person 0 dies at tick 360 holding 101 money and 7 bread, with children aged 5 and 3 (1, 2)
    // and grown children 3 and 4, in households 1 and 2. The oldest grown child takes the
    // children in; the first created is the oldest of those born on the same tick.
    for (name, second_born, takes_them) in [("older later", -25_000, 2), ("same tick", SAFE, 1)] {
        for seed in 1..=8 {
            let mut world = with_children();
            world.seed = seed;
            world.homes = vec![home(101, 7), home(0, 0), home(0, 0)];
            world.people = vec![
                person(DEAD, Some(0)),
                child(-1800, Some(0), 0),
                child(-1080, Some(0), 0),
                child(SAFE, Some(1), 0),
                child(second_born, Some(2), 0),
            ];
            let mut model = world.start().unwrap();
            for _ in 0..360 {
                model.step().unwrap();
            }
            let new_home = Value::Reference(world.household_id(takes_them));
            assert_eq!(
                home_of(&model, world.person_id(1)),
                new_home,
                "{name} {seed}"
            );
            assert_eq!(
                home_of(&model, world.person_id(2)),
                new_home,
                "{name} {seed}"
            );

            // Heirs in identifier order: both children, then both grown children. Wants of 1.
            let (u_money, u_goods) = (
                drawn(&world, "money", world.person_number(0), 4),
                drawn(&world, "goods", world.person_number(0), 4),
            );
            let places = [takes_them, takes_them, 1, 2];
            let mut expected = [(0, 0); 3];
            for (i, place) in places.into_iter().enumerate() {
                let share = |amount: i64, u: i64| {
                    let at = |k: i64| (k * amount + u) / 4;
                    at(i as i64 + 1) - at(i as i64)
                };
                expected[place].0 += share(101, u_money);
                expected[place].1 += share(7, u_goods);
            }
            for (number, held_now) in expected.into_iter().enumerate() {
                let id = world.household_id(number);
                assert_eq!(
                    held(&model, id),
                    held_now,
                    "{name} {seed} household {number}"
                );
            }
            assert_eq!(held(&model, world.state_id()), (0, 0));
            assert_eq!(
                totals(&model, world.household_id(takes_them)),
                whole_pair(8, 10)
            );
            assert_eq!(
                totals(&model, world.household_id(3 - takes_them)),
                whole_pair(4, 10)
            );

            // One transaction: the person and the household end together, the children not.
            let found = deaths(&model.take_events());
            let ended = vec![world.household_id(0), world.person_id(0)];
            assert_eq!(
                found,
                [(360, Some(world.person_id(0)), ended)],
                "{name} {seed}"
            );
        }
    }
}

#[test]
fn orphans_move_together_to_a_household_drawn_among_the_others_and_inherit() {
    // Person 0 dies holding 101 money and 7 bread. Households 1 to 3 hold one safe adult each.
    // In the first world its own children aged 4 and 3 are left; in the second, a child that is
    // not its own. With no grown child, the orphans go together to the household drawn.
    let mut chosen = [
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    ];
    for seed in 1..=16 {
        for (which, kids, others) in [
            (0, vec![(-1440, Some(0)), (-1080, Some(0))], 3),
            (1, vec![(-1440, None)], 2),
        ] {
            let mut world = with_children();
            world.seed = seed;
            world.homes = vec![home(101, 7), home(0, 0), home(0, 0), home(0, 0)];
            world.homes.truncate(others + 1);
            world.people = vec![person(DEAD, Some(0))];
            for (born, parent) in &kids {
                world.people.push(match parent {
                    Some(parent) => child(*born, Some(0), *parent),
                    None => person(*born, Some(0)),
                });
            }
            for number in 1..=others {
                world.people.push(person(SAFE, Some(number)));
            }
            let mut model = world.start().unwrap();
            for _ in 0..360 {
                model.step().unwrap();
            }
            let draw = drawn(&world, "orphans", world.person_number(0), others as i64);
            let target = 1 + draw as usize;
            chosen[which].insert(target);
            for number in 1..=kids.len() {
                let home = home_of(&model, world.person_id(number));
                assert_eq!(
                    home,
                    Value::Reference(world.household_id(target)),
                    "seed {seed}"
                );
            }
            for number in 0..=others {
                let expected = if number == target { (101, 7) } else { (0, 0) };
                assert_eq!(
                    held(&model, world.household_id(number)),
                    expected,
                    "seed {seed}"
                );
            }
            assert_eq!(held(&model, world.state_id()), (0, 0));
            let need = 4 + 2 * kids.len() as i64;
            assert_eq!(
                totals(&model, world.household_id(target)),
                whole_pair(need, 10)
            );
        }
    }
    assert!(chosen[0].len() > 1 && chosen[1].len() > 1, "{chosen:?}");
}

#[test]
fn with_no_other_household_the_children_stay_and_the_household_stays_open() {
    // Person 0 dies at 360, leaving children aged 4 and 3 (1 and 2) in the only household. At
    // 720 child 1, now 5, dies, as does child 2 at 1080, and then the household closes.
    let mut world = with_children();
    world.rows = vec![
        row(0, 0, 0, 2, 0),
        row(5, 0, 100_000, 2, 0),
        row(100, 0, 100_000, 3, 8),
    ];
    world.homes = vec![home(101, 7)];
    world.people = vec![
        person(DEAD, Some(0)),
        child(-1440, Some(0), 0),
        child(-1080, Some(0), 0),
    ];
    let mut model = world.start().unwrap();
    let (house, state) = (world.household_id(0), world.state_id());
    let at = |model: &mut econlab_model::Model, ticks: usize| {
        for _ in 0..ticks {
            model.step().unwrap();
        }
        model.take_events()
    };

    let events = at(&mut model, 360);
    assert_eq!(model.world().status(world.person_id(0)), Ok(Status::Ended));
    assert_eq!(model.world().status(house), Ok(Status::Active));
    assert_eq!(held(&model, house), (101, 7));
    assert_eq!(totals(&model, house), whole_pair(4, 0));
    assert_eq!(
        deaths(&events),
        [(360, Some(world.person_id(0)), vec![world.person_id(0)])]
    );

    at(&mut model, 360);
    assert_eq!(model.world().status(world.person_id(1)), Ok(Status::Ended));
    assert_eq!(model.world().status(world.person_id(2)), Ok(Status::Active));
    assert_eq!(model.world().status(house), Ok(Status::Active));
    assert_eq!(held(&model, house), (101, 7));
    assert_eq!(held(&model, state), (0, 0));

    at(&mut model, 360);
    assert_eq!(model.world().status(house), Ok(Status::Ended));
    assert_eq!(held(&model, house), (0, 0));
    assert_eq!(held(&model, state), (101, 7));
}

/// What the module's birth draws are at each run of the first year, from a probe, by
/// (tick, entity, runs a year).
fn birth_draws(world: &Spec) -> std::collections::BTreeMap<(u64, u64, i64), i64> {
    drawn(world, "money", 0, 1); // runs the probe
    BIRTHS.with(|b| b.borrow().clone())
}

#[test]
fn people_give_birth_by_the_birth_draw_to_newborns_who_wait_for_the_next_run() {
    // Eight adults in households of their own, each with a 50,000 in 100,000 chance a year.
    let mut found = [0, 0];
    for seed in 1..=3 {
        for (which, (every, runs)) in [("year", 1), ("month", 12)].into_iter().enumerate() {
            let mut world = spec();
            world.seed = seed;
            world.every = every.to_string();
            world.rows = vec![row(0, 50_000, 0, 2, 0)];
            world.homes = vec![home(0, 0); 8];
            world.people = (0..8).map(|n| person(-9000, Some(n))).collect();
            let draws = birth_draws(&world);

            // The births the draws give: people in identifier order, newborns from the next run.
            let step = 360 / runs as u64;
            let first = world.person_number(0);
            let (mut alive, mut next, mut expected) =
                (Vec::from_iter(first..first + 8), first + 8, vec![]);
            for tick in (step..=360).step_by(step as usize) {
                for id in alive.clone() {
                    if draws[&(tick, id, runs)] < 50_000 {
                        expected.push((tick, id));
                        alive.push(next);
                        next += 1;
                    }
                }
            }
            found[which] += expected.len();

            let mut model = world.start().unwrap();
            for _ in 0..360 {
                model.step().unwrap();
            }
            let events = model.take_events();
            let births: Vec<_> = events.iter().filter(|e| e.info.kind == "birth").collect();
            let got: Vec<_> = births
                .iter()
                .map(|e| (e.info.tick, e.info.source.unwrap()))
                .collect();
            let want: Vec<_> = expected.iter().map(|(t, who)| (*t, id(*who))).collect();
            assert_eq!(got, want, "{every} {seed}");

            // Each newborn: born this tick, the parent's child, in the parent's home, active.
            for event in births {
                let parent = event.info.source.unwrap();
                let made: Vec<_> = event
                    .changes
                    .iter()
                    .filter_map(|c| match c {
                        Change::Created { entity } => Some(*entity),
                        _ => None,
                    })
                    .collect();
                assert_eq!(made.len(), 1);
                let baby = made[0];
                let get = |name| model.world().property(baby, name).unwrap();
                assert_eq!(get("born"), Value::Integer(event.info.tick as i64));
                assert_eq!(get("parent"), Value::Reference(parent));
                assert_eq!(get("home"), model.world().property(parent, "home").unwrap());
                assert_eq!(model.world().status(baby), Ok(Status::Active));
            }
        }
    }
    assert!(found[0] > 0 && found[1] > 0, "{found:?}");

    // With a certain birth every year from age 0: one person makes 2 at 360, and both make 4 at
    // 720, the newborn being a child still. The count includes each newborn.
    let mut world = spec();
    world.rows = vec![row(0, 100_000, 0, 2, 3)];
    world.every = "year".to_string();
    world.homes = vec![home(0, 0)];
    world.people = vec![person(-9000, Some(0))];
    let mut model = world.start().unwrap();
    let house = world.household_id(0);
    let living = |model: &econlab_model::Model| {
        model
            .world()
            .entity_ids()
            .filter(|id| model.world().property(*id, "born").is_ok())
            .filter(|id| model.world().status(*id) == Ok(Status::Active))
            .count()
    };
    for _ in 0..360 {
        model.step().unwrap();
    }
    assert_eq!(living(&model), 2);
    assert_eq!(totals(&model, house), whole_pair(4, 6));
    let first = world.person_number(0);
    let births = |events: &[Event], tick: u64| -> Vec<_> {
        events
            .iter()
            .filter(|e| e.info.kind == "birth" && e.info.tick == tick)
            .map(|e| e.info.source.unwrap())
            .collect()
    };
    let mut log = model.take_events();
    assert_eq!(births(&log, 360), [id(first)]);
    for _ in 0..360 {
        model.step().unwrap();
    }
    log.extend(model.take_events());
    assert_eq!(births(&log, 720), [id(first), id(first + 1)]);
    assert_eq!(living(&model), 4);
    assert_eq!(totals(&model, house), whole_pair(8, 12));

    // Someone who dies in the run does not give birth.
    let mut world = spec();
    world.rows = vec![row(0, 100_000, 100_000, 2, 3)];
    world.every = "year".to_string();
    world.homes = vec![home(0, 0); 3];
    world.people = (0..3).map(|n| person(-9000, Some(n))).collect();
    let mut model = world.start().unwrap();
    for _ in 0..360 {
        model.step().unwrap();
    }
    let log = model.take_events();
    assert_eq!(log.iter().filter(|e| e.info.kind == "death").count(), 3);
    assert_eq!(log.iter().filter(|e| e.info.kind == "birth").count(), 0);
}
