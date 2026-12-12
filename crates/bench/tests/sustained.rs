//! Over 5 simulated years (5 x 360 days; the scenario's year is 360 ticks) the benchmark
//! village at 100 people keeps running: people, open businesses and circulating money never
//! reach zero, and the population stays within +-50% of the start.
//!
//! Checked at the end of every simulated day. Definitions, from the public `World` API:
//! - people: the count of `living("person")` (entities not ended).
//! - open businesses: the count of `living("bakery")`; a closed business has ended.
//! - money circulating: the sum of the integer `money` property over living `household`
//!   and `bakery` entities. It excludes the bank, which only issues, and the state, which
//!   only collects estates and taxes and so is not circulation.

use econlab_bench::growth_village;
use econlab_kernel::{Value, World};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

const PEOPLE: usize = 100;
const DAYS: u64 = 5 * 360;

fn circulating(world: &World) -> i64 {
    ["household", "bakery"]
        .iter()
        .flat_map(|kind| world.living(kind))
        .map(|id| match world.property(id, "money") {
            Ok(Value::Integer(money)) => money,
            other => panic!("money of {id:?} is {other:?}"),
        })
        .sum()
}

#[test]
fn people_businesses_and_money_persist_for_five_years() {
    let mut model = Model::start(growth_village(PEOPLE), &catalogue()).unwrap();
    let start = model.world().living("person").count();
    assert_eq!(start, PEOPLE);
    let (low, high) = (start / 2, start + start / 2);

    for day in 1..=DAYS {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();
        let people = world.living("person").count();
        let businesses = world.living("bakery").count();
        let money = circulating(world);
        assert!(people > 0, "day {day}: no people left");
        assert!(
            (low..=high).contains(&people),
            "day {day}: {people} people, outside {low}..={high}"
        );
        assert!(businesses > 0, "day {day}: no open business");
        assert!(money > 0, "day {day}: no money circulating");
    }
}
