//! Over a year, the chance of dying is the row's, and the expected births are the row's too,
//! however often the module runs.

mod common;
use common::population::{Spec, home, person, row, spec};

/// 10,000 adults aged 30 in 100 households, running every `every`, for a year with this table.
fn year_of(rows: Vec<common::population::Row>, every: &str) -> (usize, usize) {
    let mut world: Spec = spec();
    world.every = every.to_string();
    world.rows = rows;
    world.homes = vec![home(0, 0); 100];
    world.people = (0..10_000)
        .map(|n| person(-10_800, Some(n % 100)))
        .collect();
    let mut model = world.start().unwrap();
    let (mut births, mut deaths) = (0, 0);
    for _ in 0..360 {
        model.step().unwrap();
        for event in model.take_events() {
            births += usize::from(event.info.kind == "birth");
            deaths += usize::from(event.info.kind == "death");
        }
    }
    (births, deaths)
}

#[test]
fn each_of_10_000_people_aged_30_has_the_same_chance_of_dying_in_a_year_however_often_it_runs() {
    for every in ["year", "month", "day"] {
        let (_, deaths) = year_of(vec![row(0, 0, 50_000, 2, 0)], every);
        assert!(
            deaths.abs_diff(5_000) <= 200,
            "every {every}: {deaths} died"
        );
    }
}

#[test]
fn the_expected_births_in_a_year_are_the_rows_however_often_it_runs() {
    // Adults of 20 and over have a 50,000 in 100,000 chance a year; children none, so the
    // newborns give no births.
    for every in ["year", "month", "day"] {
        let (births, deaths) = year_of(vec![row(0, 0, 0, 2, 0), row(20, 50_000, 0, 3, 8)], every);
        assert_eq!(deaths, 0);
        assert!(
            births.abs_diff(5_000) <= 283,
            "every {every}: {births} born"
        );
    }
}
