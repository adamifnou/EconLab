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
    let mut world = spec();
    world.money = money;
    world.rows = rows;
    world.people = (0..10).map(|n| person(-9000, Some(n))).collect();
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
