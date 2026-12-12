//! The module `business`: Plan, each day's hiring (ticket 16, Scope 3).

use econlab_kernel::Value;

mod common;
use common::business::offering;
use common::business::{Bakery, Plan, business_manifest};
use common::run;

/// Scope 3's example: capital 4 (or 0), `hours_per_capital` 2, `invest` 25,
/// `labour_per_capital` 2, with this much bread unsold; returns the bakery's `hiring`.
fn hiring_with(unsold: i64, capital: i64) -> (Value, usize) {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let day = run(business_manifest(
        &plan,
        &Bakery {
            money: 100,
            bread: unsold,
            capital,
        },
    ));
    let hiring = day.model.world().property(day.ids[1], "hiring").unwrap();
    (hiring, day.count("plan"))
}

#[test]
fn plan_sets_hiring_to_capacity_plus_investment_only_when_sold_out() {
    // (unsold, capital, hiring): capacity 8 sold out invests 2; unsold goods hire to capacity;
    // no capital invests the least, labour_per_capital.
    for (unsold, capital, hiring) in [(0, 4, 10), (3, 4, 8), (0, 0, 2)] {
        let (set, plans) = hiring_with(unsold, capital);
        assert_eq!(
            set,
            Value::Integer(hiring),
            "unsold {unsold}, capital {capital}"
        );
        assert_eq!(plans, 1, "unsold {unsold}, capital {capital}");
    }
}

#[test]
fn build_turns_hours_above_capacity_into_whole_units_of_capital_and_recipe_gets_the_rest() {
    // Scope 3's example, with `recipe` at 2 hours a loaf. Per row: hours the household
    // offers, loaves unsold, capital held; then capital after, loaves after, build events.
    // Row 1: 10 hired, 2 above capacity of 8 make 1 capital, 8 left make 4 loaves.
    // Row 2: 7 hired, none above capacity, 7 left make 3 loaves.
    // Row 3: 8 hired at capacity, nothing built, 8 left make 4 loaves on top of the 3.
    // Row 4: 2 hired with no capacity make 1 capital, none left.
    for (offered, unsold, capital, capital_after, bread_after, builds) in [
        (10, 0, 4, 5, 4, 1),
        (7, 0, 4, 4, 3, 0),
        (8, 3, 4, 4, 7, 0),
        (2, 0, 0, 1, 0, 1),
    ] {
        let plan = Plan {
            hours_per_capital: 2,
            labour_per_capital: 2,
            invest: 25,
        };
        let bakery = Bakery {
            money: 100,
            bread: unsold,
            capital,
        };
        let day = run(offering(business_manifest(&plan, &bakery), offered));
        let context = format!("offered {offered}, unsold {unsold}, capital {capital}");
        assert_eq!(day.stock(1, "capital"), capital_after, "{context}");
        assert_eq!(day.stock(1, "bread"), bread_after, "{context}");
        assert_eq!(day.count("build"), builds, "{context}");
    }
}

#[test]
fn plan_and_build_events_have_no_source() {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 100,
        bread: 0,
        capital: 4,
    };
    // 10 hours offered: Plan sets hiring to 10, Build makes 1 capital.
    let day = run(offering(business_manifest(&plan, &bakery), 10));
    for kind in ["plan", "build"] {
        let sources: Vec<_> = day
            .events
            .iter()
            .filter(|e| e.info.kind == kind)
            .map(|e| e.info.source)
            .collect();
        assert_eq!(sources, [None], "{kind}");
    }
}
