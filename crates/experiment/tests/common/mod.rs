//! A manifest shared by the experiment tests on the wage modules.
#![allow(dead_code)]

use econlab_experiment::{Experiment, run};
use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_mechanisms::village;
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse};
use serde_json::{Value as Json, json};

pub const FIRMS: u32 = 40;
pub const START_WAGE: i64 = 1_000_000;

/// 40 firms paying 1,000,000 under `vacancy_wage` (δ = 1.9%, γ = 6, monthly), nothing else.
pub fn firms_manifest() -> Manifest {
    let whole = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    };
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let used = |id: &str, parameters| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters,
    };
    let mut manifest: Manifest = village();
    manifest.modules = vec![used(
        "vacancy_wage",
        vec![
            text("firm", "firm"),
            text("every", "month"),
            text("at", "start"),
            ("delta_ppm".to_string(), Value::Integer(19_000)),
            ("gamma".to_string(), Value::Integer(6)),
        ],
    )];
    manifest.absent = [
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Allocation,
        Category::Finance,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ]
    .to_vec();
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    manifest.entity_types = vec![EntityType {
        name: "firm".to_string(),
        version: 1,
        properties: ["wage", "vacancies", "full_periods"].map(whole).to_vec(),
    }];
    manifest.resources = vec![];
    manifest.initial = vec![EntityGroup {
        entity_type: "firm".to_string(),
        count: FIRMS,
        values: vec![("wage".to_string(), Value::Integer(START_WAGE).into())],
        stocks: vec![],
    }];
    manifest
}

/// The flagship study's metrics, which the experiments on the flagship reuse.
const STUDY: &str = include_str!("../flagship-check.json");

/// The flagship study's metrics over these scenarios, seeds and days, as an experiment's JSON.
pub fn flagship_study(scenarios: Vec<Json>, seeds: &[u64], days: u64) -> Json {
    let mut study: Json = serde_json::from_str(STUDY).expect("study");
    study["days"] = json!(days);
    study["seeds"] = json!(seeds);
    study["baseline"] = scenarios[0]["name"].clone();
    study["scenarios"] = json!(scenarios);
    study
}

/// Runs a study on a model, as a result's JSON.
pub fn run_study(study: &Json, model: &str) -> Json {
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(&study.to_string(), model, &catalogue).expect("valid experiment");
    serde_json::from_str(&run(&experiment, &catalogue).expect("runs")).expect("JSON")
}

/// The flagship study's metrics over these scenarios, seeds and days, as a result's JSON.
pub fn flagship(model: &str, scenarios: Vec<Json>, seeds: &[u64], days: u64) -> Json {
    run_study(&flagship_study(scenarios, seeds, days), model)
}
