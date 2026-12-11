//! The village with `population`: the same as without it, and for years with births and deaths.

use econlab_kernel::Status;
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{Manifest, Model};

mod common;
use common::population::{person, row, spec};
use common::{adjusting_village, issuing, number, of_type};

fn start(manifest: Manifest) -> Model {
    Model::start(manifest, &catalogue()).unwrap()
}

/// Ten households of one adult each (aged 24), whatever the village's rows say about them.
fn with_people(manifest: Manifest, rows: Vec<common::population::Row>, money: bool) -> Manifest {
    with_more(manifest, rows, money, "month", vec![])
}

/// The same, and these people too.
fn with_more(
    manifest: Manifest,
    rows: Vec<common::population::Row>,
    money: bool,
    every: &str,
    more: Vec<common::population::Person>,
) -> Manifest {
    let mut world = spec();
    world.money = money;
    world.rows = rows;
    world.every = every.to_string();
    world.people = (0..10).map(|n| person(-9000, Some(n))).collect();
    world.people.extend(more);
    world.added_to(manifest)
}

#[test]
fn with_no_births_or_deaths_money_village_is_the_same_with_population_every_day_of_a_year() {
    let rows = vec![row(0, 0, 0, 3, 8)];
    let mut plain = start(money_village());
    let mut populated = start(with_people(money_village(), rows, true));
    let ids = {
        let mut ids = of_type(plain.world(), "household");
        ids.extend(of_type(plain.world(), "bakery"));
        ids
    };
    for day in 1..=365 {
        plain.step().unwrap();
        populated.step().unwrap();
        for id in &ids {
            for name in ["money", "unmet", "need", "hours"] {
                let (a, b) = (plain.world(), populated.world());
                if a.property(*id, name).is_ok() {
                    assert_eq!(
                        number(a, *id, name),
                        number(b, *id, name),
                        "day {day}, {id:?} {name}"
                    );
                }
            }
            for resource in ["bread", "labour"] {
                assert_eq!(
                    plain.world().stock(*id, resource),
                    populated.world().stock(*id, resource),
                    "day {day}, {id:?} {resource}"
                );
            }
        }
    }
}

#[test]
fn five_years_with_births_and_deaths_run_with_every_allocation_and_money_module() {
    // Adults (20 and over) have 0.1 children a year and a 5% chance of dying; children die at 1%.
    let rows = || vec![row(0, 0, 1_000, 2, 0), row(20, 10_000, 5_000, 3, 8)];
    let worlds: [(&str, Manifest, bool); 5] = [
        ("administrative_allocation", village(), false),
        ("posted_prices and fixed_money", money_village(), true),
        (
            "adjusting_prices and fixed_money",
            adjusting_village(3, 75, 150),
            true,
        ),
        (
            "posted_prices and issued_money",
            issuing(money_village(), "household", 1),
            true,
        ),
        (
            "adjusting_prices and issued_money",
            issuing(adjusting_village(3, 75, 150), "bakery", 10),
            true,
        ),
    ];
    for (name, manifest, money) in worlds {
        let mut model = start(with_people(manifest, rows(), money));
        let (mut births, mut deaths) = (0, 0);
        for day in 1..=5 * 360 {
            model
                .step()
                .unwrap_or_else(|error| panic!("{name}, day {day}: {error:?}"));
            for event in model.take_events() {
                births += usize::from(event.info.kind == "birth");
                deaths += usize::from(event.info.kind == "death");
            }
        }
        assert!(
            births > 0 && deaths > 0,
            "{name}: {births} born, {deaths} died"
        );
        let alive = of_type(model.world(), "person")
            .into_iter()
            .filter(|id| model.world().status(*id) == Ok(Status::Active))
            .count();
        assert_eq!(alive, 10 + births - deaths, "{name}");
    }
}

/// What the households hold of money and bread.
fn held_by_households(model: &Model) -> (i64, i64) {
    let world = model.world();
    of_type(world, "household")
        .into_iter()
        .filter(|id| world.status(*id) == Ok(Status::Active))
        .fold((0, 0), |(money, bread), id| {
            (
                money + number(world, id, "money"),
                bread + world.stock(id, "bread").unwrap(),
            )
        })
}

#[test]
fn when_everyone_in_a_market_village_dies_the_days_complete_and_the_recipient_holds_what_the_households_had()
 {
    // Everyone is certain to die at the first run, tick 360, before the day's market (the
    // demographics phase comes first); the control has nobody die, with the same needs.
    let worlds: [(&str, Manifest); 2] = [
        (
            "adjusting_prices and fixed_money",
            adjusting_village(3, 75, 150),
        ),
        (
            "adjusting_prices and issued_money",
            issuing(adjusting_village(3, 75, 150), "bakery", 10),
        ),
    ];
    for (name, manifest) in worlds {
        let mut control = start(with_more(
            manifest.clone(),
            vec![row(0, 0, 0, 3, 8)],
            true,
            "year",
            vec![],
        ));
        for _ in 0..359 {
            control.step().unwrap();
        }
        let (money, bread) = held_by_households(&control);
        assert!(money > 0, "{name}: the households hold no money to pass on");

        let mut model = start(with_more(
            manifest,
            vec![row(0, 0, 100_000, 3, 8)],
            true,
            "year",
            vec![],
        ));
        for day in 1..=365 {
            model
                .step()
                .unwrap_or_else(|error| panic!("{name}, day {day}: {error:?}"));
        }
        let world = model.world();
        for id in of_type(world, "household") {
            assert_eq!(world.status(id), Ok(Status::Ended), "{name}");
        }
        let recipient = of_type(world, "state")[0];
        assert_eq!(
            (
                number(world, recipient, "money"),
                world.stock(recipient, "bread").unwrap()
            ),
            (money, bread),
            "{name}"
        );
    }
}

#[test]
fn a_child_who_grows_up_and_leaves_home_founds_a_household_inside_a_market_village() {
    // Nobody dies or is born; the person aged 20 in household 0 leaves at the first run.
    let mut model = start(with_more(
        adjusting_village(3, 75, 150),
        vec![row(0, 0, 0, 3, 8)],
        true,
        "year",
        vec![person(-7_200, Some(0))],
    ));
    let before = of_type(model.world(), "household").len();
    let mut left = 0;
    for day in 1..=2 * 360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error:?}"));
        left += model
            .take_events()
            .iter()
            .filter(|event| event.info.kind == "leave")
            .count();
    }
    assert_eq!(left, 1);
    assert_eq!(of_type(model.world(), "household").len(), before + 1);
}
