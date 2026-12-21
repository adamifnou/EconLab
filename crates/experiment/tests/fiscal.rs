//! The module `fiscal` on the flagship village: with the tax and the cap at 0 it changes nothing.

use econlab_experiment::{Experiment, run};
use econlab_mechanisms::catalogue;
use serde_json::{Value, json};

const BASE_MODEL: &str = include_str!("../../../docs/research/2026-12-19-flagship/model.json");
/// The flagship model with `fiscal` added (tax 0 by default); `off()` also sets `at_most` 0.
const FISCAL_MODEL: &str = include_str!("flagship-fiscal.json");
/// The flagship study's metrics, which the experiments here reuse.
const STUDY: &str = include_str!("flagship-check.json");

/// The scenario that turns the state's tax and transfers off.
pub fn off() -> Value {
    json!({"name": "off", "overrides": [
        {"module": "fiscal", "parameter": "tax", "value": {"Integer": 0}},
        {"module": "fiscal", "parameter": "at_most", "value": {"Integer": 0}},
    ]})
}

/// The flagship study's metrics over these scenarios, seeds and days, as a result's JSON.
pub fn flagship(model: &str, scenarios: Vec<Value>, seeds: &[u64], days: u64) -> Value {
    let mut study: Value = serde_json::from_str(STUDY).expect("study");
    study["days"] = json!(days);
    study["seeds"] = json!(seeds);
    study["baseline"] = scenarios[0]["name"].clone();
    study["scenarios"] = json!(scenarios);
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(&study.to_string(), model, &catalogue).expect("valid experiment");
    serde_json::from_str(&run(&experiment, &catalogue).expect("runs")).expect("JSON")
}

#[test]
fn the_flagship_with_tax_0_and_no_cap_has_the_same_summaries_as_without_the_module() {
    let plain = json!({"name": "off", "overrides": []});
    let without = flagship(BASE_MODEL, vec![plain], &[1, 2], 90);
    let with = flagship(FISCAL_MODEL, vec![off()], &[1, 2], 90);
    assert!(!without["summaries"].as_array().unwrap().is_empty());
    assert_eq!(with["summaries"], without["summaries"]);
    assert_eq!(with["rows"], without["rows"]);
}

#[test]
fn the_fixture_lists_institutions_as_present_and_has_exactly_one_state() {
    let model: Value = serde_json::from_str(FISCAL_MODEL).expect("model");
    let absent = model["absent"].as_array().unwrap();
    assert!(!absent.iter().any(|c| c == "Institutions"), "{absent:?}");
    let states: u64 = model["initial"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|group| group["entity_type"] == "state")
        .map(|group| group["count"].as_u64().unwrap())
        .sum();
    assert_eq!(states, 1);
}

/// A pension: 5% of every household's balance each month, paid out to households with no worker.
fn pension() -> Value {
    json!({"name": "pension", "overrides": [
        {"module": "fiscal", "parameter": "tax", "value": {"Integer": 500}},
    ]})
}

/// One seed's hunger over days 181 to 360 in a scenario, as (unmet, need) of households with no
/// worker and of all households. Each row's total is summed over the 30 days ending at its tick,
/// so the rows at ticks 210 to 360 add up exactly days 181 to 360.
fn hunger(result: &Value, scenario: &str, seed: u64) -> [(i64, i64); 2] {
    let sum = |metric: &str| -> i64 {
        result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| {
                row["scenario"] == scenario
                    && row["seed"] == seed
                    && row["metric"] == metric
                    && row["tick"].as_i64().unwrap() > 180
            })
            .map(|row| row["value"].as_i64().unwrap())
            .sum()
    };
    [
        (sum("unmet_noworker"), sum("need_noworker")),
        (sum("unmet"), sum("need")),
    ]
}

/// `a` is a lower share than `b`: a.0 / a.1 < b.0 / b.1, compared exactly by cross-multiplying.
fn lower((unmet, need): (i64, i64), (other_unmet, other_need): (i64, i64)) -> bool {
    i128::from(unmet) * i128::from(other_need) < i128::from(other_unmet) * i128::from(need)
}

/// Households with no worker are about 1% of need in days 181 to 360, so all-household hunger is
/// the workers' hunger, which a balance tax does not sign (ticket 45, decision 3). The test asks
/// only that the pension does not significantly worsen it: higher in at most 18 of 24 seeds.
#[test]
fn a_pension_lowers_no_worker_hunger_in_19_of_24_seeds_and_does_not_worsen_all_household_hunger() {
    let seeds: Vec<u64> = (1..=24).collect();
    let result = flagship(FISCAL_MODEL, vec![off(), pension()], &seeds, 360);
    let (mut lower_no_worker, mut higher_all) = (0, 0);
    for seed in &seeds {
        let base = hunger(&result, "off", *seed);
        let pensioned = hunger(&result, "pension", *seed);
        lower_no_worker += i32::from(lower(pensioned[0], base[0]));
        higher_all += i32::from(lower(base[1], pensioned[1]));
    }
    println!(
        "seeds: no-worker hunger lower {lower_no_worker}, all-household hunger higher {higher_all}, of 24"
    );
    assert!(
        lower_no_worker >= 19,
        "no worker lower in {lower_no_worker} of 24"
    );
    assert!(
        higher_all <= 18,
        "all households higher in {higher_all} of 24"
    );
}
