//! The module `business`: Plan, each day's hiring (ticket 16, Scope 3).

use econlab_kernel::Value;

mod common;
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
