//! A thousand people over fifty years: nobody is lost, the totals hold, and the counts of births
//! and deaths are what the chances say.

use std::collections::BTreeMap;

use econlab_kernel::{EntityId, Status, Value};
use econlab_model::Model;

mod common;
use common::population::{Row, Spec, home, person, row, spec};

fn rows() -> Vec<Row> {
    // Every age has births and deaths: adults have about 0.06 children a year each and die at
    // 5% a year; the children and the old have a few births and the old die fast.
    vec![
        row(0, 500, 500, 2, 0),
        row(20, 6_000, 5_000, 3, 8),
        row(65, 1_000, 25_000, 2, 0),
    ]
}

/// 250 households with 4 people each: one child, one 20-year-old, two grown (ages 0 to 60).
fn world(seed: u64) -> Spec {
    let mut world = spec();
    world.seed = seed;
    world.money = true;
    world.rows = rows();
    world.homes = vec![home(1_000, 40); 250];
    let ages = [3 * 360, 21 * 360, 35 * 360, 55 * 360];
    world.people = (0..1_000)
        .map(|n| person(-ages[n % 4], Some(n / 4)))
        .collect();
    world
}

fn row_at(rows: &[Row], age: i64) -> &Row {
    rows.iter().rev().find(|r| r.from <= age).unwrap()
}

struct Census {
    born: Vec<i64>,
    money: i64,
    bread: i64,
}

/// The living people by home, with checks that hold after every run, and the totals.
fn check(model: &Model, rows: &[Row], tick: i64) -> Census {
    let world = model.world();
    let mut members: BTreeMap<EntityId, (i64, i64)> = BTreeMap::new();
    let mut homes = vec![];
    let mut census = Census {
        born: vec![],
        money: 0,
        bread: 0,
    };
    for id in world.entity_ids() {
        if world.status(id) != Ok(Status::Active) {
            continue;
        }
        census.bread += world.stock(id, "bread").unwrap();
        if let Ok(Value::Integer(held)) = world.property(id, "money") {
            census.money += held;
        }
        if let Ok(Value::Integer(born)) = world.property(id, "born") {
            census.born.push(born);
            let Ok(Value::Reference(at)) = world.property(id, "home") else {
                panic!("tick {tick}: person {id:?} has no home");
            };
            let row = row_at(rows, ((tick - 1 - born) / 360).max(0));
            let total = members.entry(at).or_default();
            *total = (total.0 + row.need, total.1 + row.hours);
        } else if world.property(id, "hours").is_ok() && world.property(id, "from").is_err() {
            homes.push(id);
        }
    }
    // Every living person's home is an active household, and every active household has a living
    // member, with need and hours the members' totals.
    assert_eq!(homes.len(), members.len(), "tick {tick}");
    for id in homes {
        let (need, hours) = members
            .get(&id)
            .copied()
            .unwrap_or_else(|| panic!("tick {tick}: {id:?} is empty"));
        assert_eq!(
            world.property(id, "need"),
            Ok(Value::Integer(need)),
            "tick {tick}"
        );
        assert_eq!(
            world.property(id, "hours"),
            Ok(Value::Integer(hours)),
            "tick {tick}"
        );
    }
    census
}

/// What the chances give for these people at the run at `tick`: deaths, then births.
fn expected(rows: &[Row], born: &[i64], tick: i64) -> (f64, f64) {
    let (mut deaths, mut births) = (0.0, 0.0);
    for born in born {
        let since = tick - 1 - born;
        let row = row_at(rows, (since / 360).max(0));
        let k = (since % 360) / 30;
        births += row.births as f64 / 1_200_000.0;
        deaths += row.deaths as f64 / (1_200_000 - k * row.deaths) as f64;
    }
    (deaths, births)
}

#[test]
fn over_fifty_years_nobody_is_lost_the_totals_hold_and_the_counts_are_what_the_chances_say() {
    let table = rows();
    for seed in 1..=3 {
        let spec = world(seed);
        let mut model = spec.start().unwrap();
        let start = check(&model, &table, 0);
        let (mut births, mut deaths) = (0_i64, 0_i64);
        let (mut expect_births, mut expect_deaths) = (0.0_f64, 0.0_f64);
        let mut alive = start.born.clone();
        for tick in 1..=50 * 360_i64 {
            let run = tick % 30 == 0;
            if run {
                // Nobody changes between runs, so those alive after the last one face this one.
                let (d, b) = expected(&table, &alive, tick);
                expect_deaths += d;
                expect_births += b;
            }
            model.step().unwrap();
            for event in model.take_events() {
                births += i64::from(event.info.kind == "birth");
                deaths += i64::from(event.info.kind == "death");
            }
            if run {
                let census = check(&model, &table, tick);
                let living = census.born.len() as i64;
                assert_eq!(
                    living,
                    start.born.len() as i64 + births - deaths,
                    "seed {seed}, tick {tick}"
                );
                assert_eq!(
                    (census.money, census.bread),
                    (start.money, start.bread),
                    "seed {seed}, tick {tick}"
                );
                assert!(living > 0, "seed {seed}, tick {tick}: everyone died");
                alive = census.born;
            }
        }
        assert!(
            (births as f64 - expect_births).abs() <= 4.0 * expect_births.sqrt(),
            "seed {seed}: {births} born, expected {expect_births:.0}"
        );
        assert!(
            (deaths as f64 - expect_deaths).abs() <= 4.0 * expect_deaths.sqrt(),
            "seed {seed}: {deaths} died, expected {expect_deaths:.0}"
        );
        assert!(
            births > 100 && deaths > 100,
            "seed {seed}: {births} born, {deaths} died"
        );
    }
}
