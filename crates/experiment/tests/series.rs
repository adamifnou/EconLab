//! The runner's series for the Lengnick statistics (ticket 67), read at each month's end.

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

fn whole_type() -> ValueType {
    ValueType::Integer {
        min: Some(0),
        max: None,
    }
}

fn whole(name: &str) -> Property {
    property(name, whole_type(), false)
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

/// Two firms, three workers, two months of 21 ticks. Each firm holds 24 bread against a demand of
/// 100, below the lower band (24,000,000 under 250,000 x 100), so `inventory_pricing` adds one
/// vacancy per firm at each month's start and, with raise and cut at 0, changes no price. A
/// `snapshot` copies vacancies and `job_search` (wage 6,300,000 against reservation wage 0) then
/// hires from the jobless. Counts do not depend on the random order of service. Later series
/// (U start, V, price indices, N6, N7) reuse this fixture.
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
            "snapshot",
            &[
                ("type", text("worker")),
                ("from", text("employer")),
                ("to", text("employer_seen")),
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
                ("sample", whole_number(2)),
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
                .into_iter()
                .chain([property("bonus", whole_type(), true)])
                .collect(),
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![
                whole("reservation_wage"),
                property("employer", ValueType::Reference, true),
                property("employer_seen", ValueType::Reference, true),
            ],
        },
    ];
    manifest.initial = vec![
        EntityGroup {
            entity_type: "firm".to_string(),
            count: 2,
            values: vec![
                ("wage".to_string(), Value::Integer(6_300_000).into()),
                ("price".to_string(), Value::Integer(115).into()),
                ("demand".to_string(), Value::Integer(100).into()),
            ],
            stocks: vec![("bread".to_string(), 24)],
        },
        EntityGroup {
            entity_type: "worker".to_string(),
            count: 3,
            values: vec![],
            stocks: vec![],
        },
    ];
    manifest
}

/// The value of `metric` in each month's row (ticks 21 and 42), in tick order.
fn monthly(metric: Json) -> Vec<Json> {
    let study = json!({
        "manifest": "unused",
        "days": 42,
        "every": 21,
        "seeds": [1],
        "baseline": "base",
        "scenarios": [{"name": "base", "overrides": []}],
        "sweeps": [],
        "metrics": [metric.clone()],
    });
    let modules = catalogue();
    let experiment =
        Experiment::from_text(&study.to_string(), &manifest().to_text(), &modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
    let rows = result["rows"].as_array().unwrap();
    let mut months: Vec<_> = rows
        .iter()
        .filter(|row| row["metric"] == metric["name"])
        .map(|row| (row["tick"].as_u64().unwrap(), row["value"].clone()))
        .collect();
    months.sort_by_key(|(tick, _)| *tick);
    assert_eq!(months.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [21, 42]);
    months.into_iter().map(|(_, value)| value).collect()
}

#[test]
fn a_null_where_counts_the_workers_without_an_employer_at_each_month_end() {
    // Sanity: the fixture runs, with three workers throughout.
    assert_eq!(
        monthly(json!({"name": "workers", "count": "worker"})),
        [3, 3]
    );

    // Month 1: 2 firms each add 1 vacancy (2 in all) for 3 jobless workers, so 2 are hired and
    // 1 stays jobless: U = 1. Month 2: 2 more vacancies for the 1 jobless worker (employed
    // workers do not search): hired, U = 0.
    let jobless = json!({"name": "jobless", "count": "worker",
        "where": {"property": "employer", "null": true}});
    assert_eq!(monthly(jobless), [1, 0]);
}

#[test]
fn a_null_test_on_a_whole_number_property_keeps_only_the_null_ones() {
    // Both firms have `demand` 100 (never null) and `bonus` never set (null).
    let firms = |property: &str, is_null: bool| {
        monthly(json!({"name": "n", "count": "firm",
            "where": {"property": property, "null": is_null}}))
    };
    assert_eq!(firms("demand", true), [0, 0]);
    assert_eq!(firms("demand", false), [2, 2]);
    assert_eq!(firms("bonus", true), [2, 2]);
    assert_eq!(firms("bonus", false), [0, 0]);
}

#[test]
fn a_month_row_reads_the_jobless_at_the_start_and_the_vacancies_after_the_hire_decision() {
    // Month 1 start, after the decision and before search: all 3 workers jobless, 1 vacancy added
    // per firm (2). Month 2 start: 2 workers hired in month 1, so 1 jobless; the 2 filled
    // vacancies are re-opened by 1 per firm (2). Against month end: jobless [1, 0], vacancies [0, 1].
    let start = json!({"name": "u_start", "count": "worker",
        "where": {"property": "employer_seen", "null": true}});
    assert_eq!(monthly(start), [3, 1]);
    let seen = json!({"name": "v", "total":
        {"entity_type": "firm", "property": "vacancies_seen", "over": "end"}});
    assert_eq!(monthly(seen), [2, 2]);
}
