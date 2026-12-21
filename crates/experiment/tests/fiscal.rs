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
