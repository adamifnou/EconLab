//! An experiment row reads the `snapshot` copies: vacancies as they stood after the hire decision
//! and before search, against the month's end (ticket 77).

use econlab_experiment::{Experiment, run};
use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse};
use serde_json::{Value as Json, json};

fn property(name: &str, value_type: ValueType, optional: bool) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional,
        default: if optional {
            Value::Null
        } else {
            Value::Integer(0)
        }
        .into(),
        unit: None,
        mutable: true,
    }
}

fn whole(name: &str) -> Property {
    let whole = ValueType::Integer {
        min: Some(0),
        max: None,
    };
    property(name, whole, false)
}

fn used(id: &str, parameters: &[(&str, Value)]) -> ModuleUse {
    ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: parameters
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
    }
}

/// Three firms each short of bread, so each opens one vacancy on the month's first tick; two
/// jobless workers then fill two of them in `job_search`. A `snapshot` between the two copies
/// each firm's vacancies.
fn manifest() -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let whole_number = Value::Integer;
    let mut manifest = village();
    manifest.modules = vec![
        used(
            "inventory_pricing",
            &[
                ("worker", text("worker")),
                ("firm", text("firm")),
                ("good", text("bread")),
                ("demand", text("demand")),
                ("every", text("month")),
                ("at", text("start")),
                ("lower_band_ppm", whole_number(250_000)),
                ("upper_band_ppm", whole_number(1_000_000)),
                ("lower_bound_ppm", whole_number(1_025_000)),
                ("upper_bound_ppm", whole_number(1_150_000)),
                ("output", whole_number(63_000)),
                ("raise_ppm", whole_number(0)),
                ("cut_ppm", whole_number(0)),
            ],
        ),
        used(
            "snapshot",
            &[
                ("type", text("firm")),
                ("from", text("vacancies")),
                ("to", text("vacancies_seen")),
                ("every", text("month")),
                ("at", text("start")),
            ],
        ),
        used(
            "job_search",
            &[
                ("worker", text("worker")),
                ("firm", text("firm")),
                ("every", text("month")),
                ("at", text("start")),
                ("sample", whole_number(3)),
            ],
        ),
    ];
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
    manifest.entity_types = vec![
        EntityType {
            name: "firm".to_string(),
            version: 1,
            properties: ["wage", "vacancies", "vacancies_seen", "price", "demand"]
                .map(whole)
                .to_vec(),
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![
                whole("reservation_wage"),
                property("employer", ValueType::Reference, true),
            ],
        },
    ];
    manifest.initial = vec![
        EntityGroup {
            entity_type: "firm".to_string(),
            count: 3,
            values: vec![
                ("wage".to_string(), Value::Integer(6_300_000).into()),
                ("price".to_string(), Value::Integer(115).into()),
                ("demand".to_string(), Value::Integer(100).into()),
            ],
            stocks: vec![("bread".to_string(), 24)],
        },
        EntityGroup {
            entity_type: "worker".to_string(),
            count: 2,
            values: vec![],
            stocks: vec![],
        },
    ];
    manifest
}

#[test]
fn a_month_row_totals_vacancies_as_copied_before_search_and_as_they_stand_at_month_end() {
    let total = |name: &str, property: &str| json!({"name": name, "total": {"entity_type": "firm", "property": property, "over": "end"}});
    let study = json!({
        "manifest": "unused",
        "days": 21,
        "every": 21,
        "seeds": [1],
        "baseline": "base",
        "scenarios": [{"name": "base", "overrides": []}],
        "sweeps": [],
        "metrics": [total("seen", "vacancies_seen"), total("left", "vacancies")],
    });
    let modules = catalogue();
    let experiment =
        Experiment::from_text(&study.to_string(), &manifest().to_text(), &modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();

    let rows = result["rows"].as_array().unwrap();
    let value = |metric: &str| {
        let row = rows.iter().find(|row| row["metric"] == metric).unwrap();
        assert_eq!(row["tick"], 21, "{row}");
        row["value"].clone()
    };
    assert_eq!(value("seen"), 3);
    assert_eq!(value("left"), 1);
}

#[test]
fn a_scenario_overriding_a_module_listed_twice_is_refused_naming_the_scenario_and_module() {
    let mut manifest = manifest();
    manifest.entity_types[0]
        .properties
        .push(whole("vacancies_again"));
    let mut again = manifest.modules[1].clone();
    again.parameters[2].1 = Value::String("vacancies_again".to_string());
    manifest.modules.insert(2, again);
    let study = json!({
        "manifest": "unused",
        "days": 21,
        "every": 21,
        "seeds": [1],
        "baseline": "base",
        "scenarios": [
            {"name": "base", "overrides": []},
            {"name": "tweak", "overrides": [
                {"module": "snapshot", "parameter": "every", "value": {"String": "month"}},
            ]},
        ],
        "sweeps": [],
        "metrics": [],
    });
    let modules = catalogue();

    let refused = Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules)
        .and_then(|experiment| experiment.manifest_for("tweak", 1).map(|_| ()))
        .unwrap_err()
        .to_string();

    assert!(refused.contains("tweak"), "{refused}");
    assert!(refused.contains("snapshot"), "{refused}");
}
