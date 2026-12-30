//! The village on `adjusting_prices`: one day, a year, and the same as `posted_prices` at 0%.

use econlab_kernel::{EntityId, Value, World};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::Model;

mod common;
use common::{
    adjusting_village, everyones_money, issuing, kinds, number, of_type, set_parameter, transfers,
};

fn start(manifest: econlab_model::Manifest) -> Model {
    Model::start(manifest, &catalogue()).unwrap()
}

#[test]
fn the_four_combinations_of_day_1_match_the_table() {
    // Each eats, wage, price, hours hired, loaves sold, wage after, price after (each the lowest
    // and highest the random rounding of a fractional step allows), bakery after, each
    // household after.
    let table = [
        (5, 75, 150, 80, 40, (78, 79), (157, 158), 6000, 0),
        (3, 75, 150, 80, 30, (78, 79), (142, 143), 4500, 150),
        (5, 100, 200, 60, 30, (95, 95), (210, 210), 6000, 0),
        (2, 100, 200, 60, 20, (95, 95), (190, 190), 4000, 200),
    ];
    for (eats, wage, price, hired, sold, wage_after, price_after, bakery_after, each_after) in table
    {
        let mut model = start(adjusting_village(eats, wage, price));
        model.step().unwrap();
        let events = model.take_events();
        let row = format!("eats {eats}, wage {wage}, price {price}");
        let world = model.world();
        let households = of_type(world, "household");
        let bakery = of_type(world, "bakery")[0];
        let moved = |kind: &str| -> i64 { transfers(&events, 1, kind).iter().map(|t| t.3).sum() };
        assert_eq!(moved("hire"), hired, "{row}");
        assert_eq!(moved("sell"), sold, "{row}");
        let count = |kind: &str| kinds(&events, 1).iter().filter(|k| **k == kind).count();
        assert_eq!((count("hire"), count("sell")), (1, 1), "{row}");
        let price_now = number(world, bakery, "price");
        assert!(
            (price_after.0..=price_after.1).contains(&price_now),
            "{row}: price {price_now}"
        );
        assert_eq!(number(world, bakery, "money"), bakery_after, "{row}");
        for id in households {
            let wage_now = number(world, id, "wage");
            assert!(
                (wage_after.0..=wage_after.1).contains(&wage_now),
                "{row}: wage {wage_now}"
            );
            assert_eq!(number(world, id, "money"), each_after, "{row}");
        }
    }
}

/// Runs a year, checking every day, and returns the sums over the last 30 days of the bakery's
/// price and of all households' wages, and the final price and wages.
fn year(manifest: econlab_model::Manifest, issued_a_day: i64) -> (i128, i128, i64, Vec<i64>) {
    let mut model = start(manifest);
    let households = of_type(model.world(), "household");
    let bakery = of_type(model.world(), "bakery")[0];
    let (mut prices, mut wages) = (0_i128, 0_i128);
    for day in 1..=365_i64 {
        model.step().unwrap();
        let world = model.world();
        let money = everyones_money(world);
        assert!(money.iter().all(|m| *m >= 0), "day {day}");
        assert_eq!(
            money.iter().sum::<i64>(),
            6000 + issued_a_day * day,
            "day {day}"
        );
        let price = number(world, bakery, "price");
        assert!(price >= 1, "day {day}");
        for id in &households {
            assert!(number(world, *id, "wage") >= 1, "day {day}");
        }
        if day > 335 {
            prices += i128::from(price);
            wages += households
                .iter()
                .map(|id| i128::from(number(world, *id, "wage")))
                .sum::<i128>();
        }
    }
    let last = |world: &World, id: &EntityId, name: &str| number(world, *id, name);
    let world = model.world();
    let ends = households
        .iter()
        .map(|id| last(world, id, "wage"))
        .collect();
    (prices, wages, number(world, bakery, "price"), ends)
}

#[test]
fn new_money_for_the_bakery_more_than_doubles_prices_and_wages_and_a_satiated_village_sinks_below_10()
 {
    for seed in 1..=5 {
        let mut alone = adjusting_village(5, 75, 150);
        alone.seed = seed;
        let (base_prices, base_wages, ..) = year(alone, 0);
        let mut fed = issuing(adjusting_village(5, 75, 150), "bakery", 60);
        fed.seed = seed;
        let (prices, wages, ..) = year(fed, 60);
        assert!(
            prices > 2 * base_prices,
            "seed {seed}: {prices} vs {base_prices}"
        );
        assert!(
            wages > 2 * base_wages,
            "seed {seed}: {wages} vs {base_wages}"
        );

        let mut satiated = adjusting_village(3, 75, 150);
        satiated.seed = seed;
        let (_, _, price, wages) = year(satiated, 0);
        assert!(price < 10, "seed {seed}: price {price}");
        assert!(wages.iter().all(|w| *w < 10), "seed {seed}: {wages:?}");
    }
}

#[test]
fn at_0_percent_with_the_village_wage_and_price_every_day_matches_posted_prices() {
    for seed in [1, 2, 3] {
        let mut flat = adjusting_village(3, 1, 2);
        flat.seed = seed;
        set_parameter(
            &mut flat,
            "adjusting_prices",
            "wage_change",
            Value::Integer(0),
        );
        set_parameter(
            &mut flat,
            "adjusting_prices",
            "price_change",
            Value::Integer(0),
        );
        let bakery = flat.initial.len() - 1;
        flat.initial[bakery]
            .values
            .iter_mut()
            .find(|(name, _)| name == "money")
            .unwrap()
            .1 = Value::Integer(60).into();
        let mut posted = money_village();
        posted.seed = seed;
        let (mut flat, mut posted) = (start(flat), start(posted));
        for day in 1..=365 {
            flat.step().unwrap();
            posted.step().unwrap();
            let (a, b) = (flat.world(), posted.world());
            let ids: Vec<_> = b.entity_ids().collect();
            for id in ids {
                let label = format!("seed {seed}, day {day}, {id:?}");
                assert_eq!(a.property(id, "money"), b.property(id, "money"), "{label}");
                assert_eq!(a.property(id, "unmet"), b.property(id, "unmet"), "{label}");
                for resource in ["bread", "labour"] {
                    assert_eq!(a.stock(id, resource), b.stock(id, resource), "{label}");
                }
            }
        }
    }
}
