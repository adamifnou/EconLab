//! `liquidation` on the flagship village, matched against the same seed without it: the two runs
//! are identical until the first day a business sells capital, and on that day the state holds
//! less capital, by exactly the units sold (ticket 46, decision 5).

use std::collections::BTreeMap;

use serde_json::{Value, json};

mod common;
use common::{flagship_study, run_study};

const BASE_MODEL: &str = include_str!("../../../docs/research/2026-12-19-flagship/model.json");

fn business(parameter: &str, value: Value) -> Value {
    json!({"module": "business", "parameter": parameter, "value": value})
}

/// Capital sold at 30% of what it costs to build, to the bakeries that sold out.
fn liquidating() -> Value {
    json!({"name": "liquidation", "overrides": [
        business("liquidation", json!({"Integer": 30})),
        business("worker", json!({"String": "household"})),
        business("wage", json!({"String": "wage"})),
    ]})
}

/// Per day: the state's capital at the end of it, and the units sold that day.
type Days = BTreeMap<i64, (i64, i64)>;

fn days(result: &Value, scenario: &str, seed: u64) -> Days {
    let mut days = Days::new();
    for row in result["rows"].as_array().unwrap() {
        if row["scenario"] != scenario || row["seed"] != seed {
            continue;
        }
        let day = days.entry(row["tick"].as_i64().unwrap()).or_default();
        let value = row["value"].as_i64().unwrap();
        match row["metric"].as_str().unwrap() {
            "capital_state" => day.0 = value,
            "units_sold" => day.1 = value,
            other => panic!("{other}"),
        }
    }
    days
}

#[test]
fn until_the_first_sale_the_state_holds_the_same_capital_with_and_without_liquidation_then_less() {
    let seeds: Vec<u64> = (1..=24).collect();
    let off = json!({"name": "off", "overrides": []});
    let mut study = flagship_study(vec![off, liquidating()], &seeds, 360);
    study["every"] = json!(1);
    study["metrics"] = json!([
        {"name": "capital_state", "stock": {"entity_type": "state", "resource": "capital"}},
        {"name": "units_sold", "flow": {
            "change": "transferred", "resource": "capital", "event": "liquidate"}},
    ]);
    let result = run_study(&study, BASE_MODEL);
    let mut with_a_sale = 0;
    for seed in &seeds {
        let (off, on) = (
            days(&result, "off", *seed),
            days(&result, "liquidation", *seed),
        );
        assert!(off.len() >= 360, "seed {seed}: {} days", off.len());
        let Some((&first, &(_, sold))) = on.iter().find(|(_, (_, sold))| *sold > 0) else {
            continue;
        };
        with_a_sale += 1;
        for (day, (state, _)) in &on {
            if *day < first {
                assert_eq!(*state, off[day].0, "seed {seed}, day {day}");
            }
        }
        assert_eq!(
            on[&first].0,
            off[&first].0 - sold,
            "seed {seed}, day {first}: {sold} units sold"
        );
    }
    println!("seeds with a sale: {with_a_sale} of 24");
    assert!(
        with_a_sale >= 8,
        "only {with_a_sale} of 24 seeds had a sale"
    );
}
