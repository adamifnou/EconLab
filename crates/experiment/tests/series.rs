//! The runner's series for the Lengnick statistics (ticket 67), read at each month's end.

use econlab_experiment::{Experiment, ExperimentError, run};
use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{Category, Description, EntityGroup, Interface, Manifest, Module, ModuleUse};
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
    monthly_in(&manifest(), metric)
}

fn monthly_in(manifest: &Manifest, metric: Json) -> Vec<Json> {
    let row = metric["name"].clone();
    monthly_row(manifest, metric, &row)
}

/// Like `monthly_in`, for a metric whose rows are named differently (a distribution's `name.mean`).
fn monthly_row(manifest: &Manifest, metric: Json, row_name: &Json) -> Vec<Json> {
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
        Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
    let rows = result["rows"].as_array().unwrap();
    let mut months: Vec<_> = rows
        .iter()
        .filter(|row| row["metric"] == *row_name)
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

/// The fixture with prices that swing every day: each firm rotates `price`, `q` and `r` through
/// three daily copies (price from q, q from r, r from price, in that order), which after the first
/// day sends `price` between 10 and 12 on alternate days. `price_seen` copies the price at each
/// month's start, before the swing. Firm A starts at (price, q, r) = (10, 10, 12) and firm B at
/// (12, 10, 12). Either way day 1 ends at (10, 12, 10), day 2 at (12, 10, 12), and so on: the
/// price is 10 after each odd day and 12 after each even one.
fn swinging_manifest() -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let copy = |from: &str, to: &str, every: &str| {
        used(
            "snapshot",
            &[
                ("type", text("firm")),
                ("from", text(from)),
                ("to", text(to)),
                ("every", text(every)),
                ("at", text("start")),
            ],
        )
    };
    let mut manifest = manifest();
    manifest.modules.splice(
        0..0,
        [
            copy("price", "price_seen", "month"),
            copy("q", "price", "day"),
            copy("r", "q", "day"),
            copy("price", "r", "day"),
        ],
    );
    manifest.entity_types[0]
        .properties
        .extend([whole("price_seen"), whole("q"), whole("r")]);
    let firm = |price: i64| EntityGroup {
        entity_type: "firm".to_string(),
        count: 1,
        values: vec![
            ("wage".to_string(), Value::Integer(6_300_000).into()),
            ("price".to_string(), Value::Integer(price).into()),
            ("q".to_string(), Value::Integer(10).into()),
            ("r".to_string(), Value::Integer(12).into()),
            ("demand".to_string(), Value::Integer(100).into()),
        ],
        stocks: vec![("bread".to_string(), 24)],
    };
    manifest.initial.splice(0..1, [firm(10), firm(12)]);
    manifest
}

#[test]
fn a_differs_from_where_counts_the_firms_whose_month_end_price_is_not_the_month_start_copy() {
    let manifest = swinging_manifest();
    let total = |property: &str| {
        monthly_in(
            &manifest,
            json!({"name": "t", "total": {"entity_type": "firm", "property": property, "over": "end"}}),
        )
    };
    // Sanity, by hand: after day 21 (odd) both prices are 10, after day 42 (even) both are 12.
    assert_eq!(total("price"), [20, 24]);
    // The copy is the price before each month's first swing: month 1 starts at 10 and 12, month 2
    // at the 10 and 10 that day 21 left.
    assert_eq!(total("price_seen"), [22, 20]);

    // Month 1: firm A went 10, 12, ..., 10 and is back where it started (unchanged, N6); firm B
    // went 12 to 10 (changed): 1. Month 2: both went 10 to 12: 2.
    let changed = json!({"name": "changed", "count": "firm",
        "where": {"property": "price", "differs_from": "price_seen"}});
    assert_eq!(monthly_in(&manifest, changed), [1, 2]);
}

#[test]
fn a_values_metric_lists_each_kept_firms_whole_number_in_entity_order() {
    let manifest = swinging_manifest();
    // Sanity: the same property by `total` (10 + 12, then 10 + 10), as in the test above.
    let total = json!({"name": "t", "total":
        {"entity_type": "firm", "property": "price_seen", "over": "end"}});
    assert_eq!(monthly_in(&manifest, total), [22, 20]);

    // The month-start copies, firm A (created first) then firm B: month 1 starts at 10 and 12,
    // month 2 at the 10 and 10 that day 21 left, so the order matters in month 1 only.
    let values = |filter: Json| {
        let mut metric = json!({"name": "v", "values":
            {"entity_type": "firm", "property": "price_seen"}});
        if !filter.is_null() {
            metric["where"] = filter;
        }
        monthly_in(&manifest, metric)
    };
    assert_eq!(values(Json::Null), [json!([10, 12]), json!([10, 10])]);
    // A `where` keeps only the firms at 11 or more: B in month 1, none in month 2.
    let high = json!({"property": "price_seen", "at_least": 11});
    assert_eq!(values(high), [json!([12]), json!([])]);
}

#[test]
fn a_values_metric_with_ids_true_adds_the_kept_entity_ids_parallel_to_its_values() {
    let manifest = swinging_manifest();
    // The whole month-1 row of one `values` metric (not only its value), at tick 21.
    let row = |extra: Json, filter: Json| {
        let mut metric = json!({"name": "v", "values":
            {"entity_type": "firm", "property": "price_seen"}});
        if !filter.is_null() {
            metric["where"] = filter;
        }
        if !extra.is_null() {
            metric["ids"] = extra;
        }
        let study = json!({"manifest": "unused", "days": 42, "every": 21, "seeds": [1],
            "baseline": "base", "scenarios": [{"name": "base", "overrides": []}],
            "sweeps": [], "metrics": [metric]});
        let modules = catalogue();
        let experiment = Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules)
            .expect("valid");
        let result: Json =
            serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
        let rows = result["rows"].as_array().unwrap();
        rows.iter()
            .find(|r| r["metric"] == "v" && r["tick"] == 21)
            .expect("row")
            .clone()
    };
    // Without the field the row is unchanged: no `ids` key (and the values are as above).
    let plain = row(Json::Null, Json::Null);
    assert_eq!(plain["value"], json!([10, 12]));
    assert!(
        plain.get("ids").is_none(),
        "no ids key without the field: {plain}"
    );

    // With it, one id per value, two different firms, same row otherwise.
    let with = row(json!(true), Json::Null);
    assert_eq!(with["value"], json!([10, 12]));
    let ids = with["ids"].as_array().expect("an ids array").clone();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);

    // A `where` keeps firm B only (12): its id is the second of the unfiltered ids.
    let high = row(
        json!(true),
        json!({"property": "price_seen", "at_least": 11}),
    );
    assert_eq!(high["value"], json!([12]));
    assert_eq!(high["ids"], json!([ids[1].clone()]));
}

/// One firm (entity 0, wage 60, 320 money), two workers (1 and 2, 8 hours, both employed by it,
/// holding 40 and 240), and a state (3, no money). Over 21-tick months: `employment` pays wages,
/// `payout` shares the firm's profit above a 10% buffer by money, and `fiscal` taxes half of what
/// a worker holds above 301 and keeps it (reserve too large to pay back), as the spending.
fn pay_village() -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let held = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let used = |id: &str, parameters: Vec<(String, Value)>| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters,
    };
    let mut manifest = village();
    manifest.modules = vec![
        used("fixed_money", vec![text("property", "money")]),
        used(
            "employment",
            vec![
                text("worker", "worker"),
                text("firm", "firm"),
                text("labour", "labour"),
                text("money", "money"),
                text("every", "month"),
            ],
        ),
        used(
            "payout",
            vec![
                text("holder", "worker"),
                text("firm", "firm"),
                text("money", "money"),
                text("every", "month"),
                ("buffer_ppm".to_string(), Value::Integer(100_000)),
            ],
        ),
        used(
            "fiscal",
            vec![
                text("state", "state"),
                text("money", "money"),
                text("taxed", "worker"),
                ("tax".to_string(), Value::Integer(5_000)),
                ("exempt".to_string(), Value::Integer(301)),
                text("paid", "firm"),
                ("reserve".to_string(), Value::Integer(1_000_000)),
                text("every", "month"),
                ("effective".to_string(), Value::Integer(22)),
            ],
        ),
    ];
    manifest.absent = [
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Allocation,
        Category::Ownership,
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
            properties: ["money", "wage", "employees", "vacancies"]
                .map(whole)
                .to_vec(),
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![
                whole("money"),
                whole("hours"),
                whole("worked"),
                whole("income"),
                property("employer", ValueType::Reference, true),
                Property {
                    default: Value::Boolean(false).into(),
                    ..property("jobless", ValueType::Boolean, false)
                },
            ],
        },
        EntityType {
            name: "state".to_string(),
            version: 1,
            properties: vec![whole("money")],
        },
    ];
    let group = |entity_type: &str, values| EntityGroup {
        entity_type: entity_type.to_string(),
        count: 1,
        values,
        stocks: vec![],
    };
    let worker = |money| {
        group(
            "worker",
            vec![
                held("hours", 8),
                held("money", money),
                (
                    "employer".to_string(),
                    Value::Reference(serde_json::from_value(json!(0)).unwrap()).into(),
                ),
            ],
        )
    };
    manifest.initial = vec![
        group("firm", vec![held("money", 320), held("wage", 60)]),
        worker(40),
        worker(240),
        group("state", vec![]),
    ];
    manifest
}

#[test]
fn an_increases_metric_gives_each_kept_workers_gross_pay_in_the_window_since_its_last_row() {
    let manifest = pay_village();
    let rows = |metric: Json| {
        let study = json!({"manifest": "unused", "days": 42, "every": 21, "seeds": [1],
            "baseline": "base", "scenarios": [{"name": "base", "overrides": []}],
            "sweeps": [], "metrics": [metric]});
        let modules = catalogue();
        let experiment = Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules)
            .expect("valid");
        let result: Json =
            serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
        let mut rows: Vec<Json> = result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["metric"] == "m")
            .cloned()
            .collect();
        rows.sort_by_key(|r| r["tick"].as_u64().unwrap());
        rows
    };
    // Sanity, by hand. Month 1: wages of 60 each leave 100 and 300 and the firm 200; its buffer
    // is 12 (10% of 120), so it pays 188 out, 47 and 141 (shares 100:300): 147 and 441. Month 2:
    // the firm's 12 pays 6 each (below), so 153 and 447; the tax, effective from tick 22, then takes
    // half of what worker 2 holds above 301.
    let money = json!({"name": "m", "values": {"entity_type": "worker", "property": "money"}});
    let held = rows(money);
    assert_eq!(held[0]["value"], json!([147, 441]));
    assert_eq!(held[1]["value"][0], 153);
    // Worker 2 was taxed (by 70 or 73, by whether the tax comes before or after that day's pay).
    assert!(
        held[1]["value"][1].as_i64().unwrap() < 447,
        "taxed: {}",
        held[1]["value"]
    );

    let increases = |filter: Json| {
        let mut metric = json!({"name": "m", "increases":
            {"entity_type": "worker", "property": "money"}});
        if !filter.is_null() {
            metric["where"] = filter;
        }
        rows(metric)
    };
    let all = increases(Json::Null);
    assert_eq!(all.len(), 2);
    // Month 1 gross: wage 60 + payout 47, and wage 60 + payout 141.
    // Month 2 only: the firm holds 12 against a bill of 120, so each worker gets 60 x 12 / 120 =
    // 6 and nothing is left to pay out. The window has reset (not 113 and 207), and the tax
    // that cut worker 2 in month 2 is not taken off: spending does not reduce it.
    assert_eq!(all[0]["value"], json!([107, 201]));
    assert_eq!(all[1]["value"], json!([6, 6]));
    // Always with the ids, one per value, two different workers.
    let ids = all[0]["ids"].as_array().expect("ids").clone();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert_eq!(all[1]["ids"], all[0]["ids"]);

    // A `where` keeps the workers holding at least 200 at the row's tick: worker 2 only (441, then taxed but over 200).
    let rich = increases(json!({"property": "money", "at_least": 200}));
    assert_eq!(rich[0]["value"], json!([201]));
    assert_eq!(rich[0]["ids"], json!([ids[1].clone()]));
}

#[test]
fn a_metric_with_its_own_every_has_rows_only_at_its_ticks_and_its_window_spans_them() {
    let manifest = pay_village();
    let pay = |name: &str, every: Json| {
        let mut metric = json!({"name": name, "increases":
            {"entity_type": "worker", "property": "money"}});
        if !every.is_null() {
            metric["every"] = every;
        }
        metric
    };
    let study = json!({"manifest": "unused", "days": 84, "every": 21, "seeds": [1],
        "baseline": "base", "scenarios": [{"name": "base", "overrides": []}], "sweeps": [],
        "metrics": [pay("monthly", Json::Null), pay("bimonthly", json!(42))]});
    let modules = catalogue();
    let experiment =
        Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
    let rows = |name: &str| {
        let mut rows: Vec<Json> = result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["metric"] == name)
            .cloned()
            .collect();
        rows.sort_by_key(|r| r["tick"].as_u64().unwrap());
        rows
    };
    let ticks = |rows: &[Json]| {
        rows.iter()
            .map(|r| r["tick"].as_u64().unwrap())
            .collect::<Vec<_>>()
    };
    let (monthly, bimonthly) = (rows("monthly"), rows("bimonthly"));
    // The experiment's every keeps its rows; the metric's own every keeps only its multiples.
    assert_eq!(ticks(&monthly), [21, 42, 63, 84]);
    assert_eq!(ticks(&bimonthly), [42, 84]);
    // Months 1 and 2 pay [107, 201] and [6, 6] (as in the test above): the 42-day window is
    // their sum, not the last month's alone.
    assert_eq!(monthly[0]["value"], json!([107, 201]));
    assert_eq!(monthly[1]["value"], json!([6, 6]));
    assert_eq!(bimonthly[0]["value"], json!([113, 207]));
    // And so on over the next window, with the same ids.
    let sum = |a: &Json, b: &Json| {
        json!([
            a[0].as_i64().unwrap() + b[0].as_i64().unwrap(),
            a[1].as_i64().unwrap() + b[1].as_i64().unwrap()
        ])
    };
    assert_eq!(
        bimonthly[1]["value"],
        sum(&monthly[2]["value"], &monthly[3]["value"])
    );
    assert_eq!(bimonthly[1]["ids"], monthly[3]["ids"]);
}

#[test]
fn a_flow_and_a_sum_total_with_their_own_every_report_the_whole_span_since_their_last_row() {
    let manifest = pay_village();
    let flow = json!({"change": "increase", "entity_type": "worker", "property": "money"});
    let sum = json!({"entity_type": "worker", "property": "money", "over": "sum"});
    let study = |every: Json| {
        let mut metrics = vec![
            json!({"name": "flow", "flow": flow}),
            json!({"name": "sum", "total": sum}),
        ];
        for metric in &mut metrics {
            if !every.is_null() {
                metric["every"] = every.clone();
            }
        }
        json!({"manifest": "unused", "days": 84, "every": 21, "seeds": [1],
            "baseline": "base", "scenarios": [{"name": "base", "overrides": []}],
            "sweeps": [], "metrics": metrics})
    };
    let modules = catalogue();
    let rows = |every: Json, name: &str| -> Vec<(u64, i64)> {
        let experiment =
            Experiment::from_text(&study(every).to_string(), &manifest.to_text(), &modules)
                .expect("valid");
        let result: Json =
            serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
        let mut rows: Vec<_> = result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["metric"] == name)
            .map(|r| (r["tick"].as_u64().unwrap(), r["value"].as_i64().unwrap()))
            .collect();
        rows.sort();
        rows
    };
    for name in ["flow", "sum"] {
        let monthly = rows(Json::Null, name);
        let bimonthly = rows(json!(42), name);
        let ticks = |rows: &[(u64, i64)]| rows.iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(ticks(&monthly), [21, 42, 63, 84], "{name}");
        assert_eq!(ticks(&bimonthly), [42, 84], "{name}");
        assert_eq!(bimonthly[0].1, monthly[0].1 + monthly[1].1, "{name} at 42");
        assert_eq!(bimonthly[1].1, monthly[2].1 + monthly[3].1, "{name} at 84");
        assert!(
            bimonthly[0].1 > monthly[1].1,
            "{name}: more than the last month alone"
        );
    }
    // The flow of the first two months is the gross pay of the test above: 107 + 201, then 6 + 6.
    let flow = rows(Json::Null, "flow");
    assert_eq!((flow[0].1, flow[1].1), (308, 12));
}

/// A module that only provides an interface, so `adjusting_prices` finds the demand and money it
/// needs (the stand-ins of `search.rs`).
fn stub(id: &str, category: Category, interface: &str, version: u32) -> Module {
    Module {
        id: id.to_string(),
        version: 1,
        categories: vec![category],
        provides: vec![Interface {
            name: interface.to_string(),
            version,
        }],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![],
        description: Description::default(),
        repeatable: false,
        install: |_| Ok(()),
    }
}

fn reference(name: &str) -> Property {
    property(name, ValueType::Reference, true)
}

/// Three households shop at two bakeries by `adjusting_prices` sequential shopping, with plans
/// per month and prices that never move (`price_change` 0). Each household has one link, so its
/// shopping does not depend on the order of service or of visits; bakeries are ids 3 and 4.
///
/// | household | plan | money | link | bakery | price | stock |
/// |-----------|------|-------|------|--------|-------|-------|
/// | H1 (id 0) | 10   | 100   | B1   | B1     | 4     | 6     |
/// | H2 (id 1) | 3    | 100   | B2   | B2     | 8     | 10    |
/// | H3 (id 2) | 5    | 20    | B2   | |      |       |       |
///
/// A plan of c over a month of 21 days gives goods per day that add up to exactly c (the
/// per-household draw only moves them between days), and each is at most 1 a day.
fn shopping_manifest() -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let mut manifest = money_village();
    let used = |id: &str, parameters: Vec<(&str, Value)>| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: parameters
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    };
    manifest.modules = vec![
        used("demand_stub", vec![]),
        used("money_stub", vec![]),
        used(
            "adjusting_prices",
            vec![
                ("household", text("household")),
                ("producer", text("bakery")),
                ("labour", text("labour")),
                ("good", text("bread")),
                ("money", text("money")),
                ("wage_change", Value::Integer(0)),
                ("price_change", Value::Integer(0)),
                ("link", text("link")),
                ("known", Value::Integer(1)),
                // Nobody may switch seller, so each link stays.
                ("switch_ppm", Value::Integer(1_000_000)),
                ("visits", Value::Integer(1)),
                ("plan", text("plan")),
                ("plan_period", text("month")),
                ("eat", Value::Boolean(true)),
            ],
        ),
    ];
    manifest.absent = vec![
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ];
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    let rate = |name: &str| Property {
        value_type: ValueType::Integer {
            min: Some(1),
            max: None,
        },
        default: Value::Integer(1).into(),
        ..whole(name)
    };
    for (entity_type, extra) in [
        ("household", vec![rate("wage"), whole("plan")]),
        ("bakery", vec![rate("price")]),
    ] {
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == entity_type)
            .unwrap()
            .properties
            .extend(extra);
    }
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    let number = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let id = |number: u64| serde_json::from_value(json!(number)).unwrap();
    let household = |plan: i64, money: i64| EntityGroup {
        entity_type: "household".to_string(),
        count: 1,
        values: vec![
            number("wanted", 0),
            number("money", money),
            number("hours", 0),
            number("wage", 1),
            number("plan", plan),
        ],
        stocks: vec![],
    };
    let bakery = |price: i64, bread: i64| EntityGroup {
        entity_type: "bakery".to_string(),
        count: 1,
        values: vec![number("money", 0), number("price", price)],
        stocks: vec![("bread".to_string(), bread)],
    };
    let link = |buyer: u64, seller: u64| EntityGroup {
        entity_type: "link".to_string(),
        count: 1,
        values: vec![
            ("buyer".to_string(), Value::Reference(id(buyer)).into()),
            ("seller".to_string(), Value::Reference(id(seller)).into()),
        ],
        stocks: vec![],
    };
    manifest.initial = vec![
        household(10, 100),
        household(3, 100),
        household(5, 20),
        bakery(4, 6),
        bakery(8, 10),
        link(0, 3),
        link(1, 4),
        link(2, 4),
    ];
    manifest
}

#[test]
fn the_price_indices_and_the_unsatisfied_demand_inputs_read_a_month_of_sales() {
    let mut modules = catalogue();
    modules.push(stub(
        "demand_stub",
        Category::Behavior,
        "household_demand",
        2,
    ));
    modules.push(stub("money_stub", Category::Finance, "money", 1));
    let manifest = shopping_manifest();
    let read = |metric: Json, row: &str| {
        let study = json!({
            "manifest": "unused", "days": 42, "every": 21, "seeds": [1], "baseline": "base",
            "scenarios": [{"name": "base", "overrides": []}], "sweeps": [], "metrics": [metric],
        });
        let experiment = Experiment::from_text(&study.to_string(), &manifest.to_text(), &modules)
            .expect("valid");
        let result: Json =
            serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
        let mut rows: Vec<_> = result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["metric"] == row)
            .map(|r| (r["tick"].as_u64().unwrap(), r["value"].clone()))
            .collect();
        rows.sort_by_key(|(tick, _)| *tick);
        rows.into_iter().map(|(_, v)| v).collect::<Vec<_>>()
    };

    // Unweighted index: the mean of the two prices, 4 and 8, which never move.
    let prices =
        json!({"name": "price", "distribution": {"entity_type": "bakery", "property": "price"}});
    assert_eq!(read(prices, "price.mean"), [6.0, 6.0]);

    // Month 1. H1 asks 10 of B1, which holds 6: it buys 6 at 4 (24) and is cut by a stock-out of
    // 4. H2 buys its 3 at 8 (24) from B2's 10. H3 wants 5 at 8 with 20 in hand, so it affords 2
    // (16) and is cut by the affordability cap of 3. Each buyer has one seller, so no total depends
    // on the order. Goods: 6 + 3 + 2 = 11; money to bakeries: 24 + 24 + 16 = 64 (sales-weighted
    // index 64 / 11). Month 2. B1 is empty, so H1 buys 0 (stock-out of 10). H2 buys its 3 (24)
    // from B2's 5 left. H3 has 4 left, under the price 8: 0 bought (cap of 5). Goods 3; money 24
    // (index 8). Plans total 18 in both: unsatisfied 18 - 11 = 7 (4 stock-out, 3 cap), then
    // 18 - 3 = 15 (10 stock-out, 5 cap).
    let sold = |resource: &str| {
        json!({"name": "goods", "flow": {"change": "transferred",
        "resource": resource, "entity_type": "household", "event": "sell"}})
    };
    assert_eq!(read(sold("bread"), "goods"), [11, 3]);
    let income = json!({"name": "income", "flow": {"change": "increase",
        "property": "money", "entity_type": "bakery", "event": "sell"}});
    assert_eq!(read(income, "income"), [64, 24]);
    let plans = json!({"name": "plans", "total":
        {"entity_type": "household", "property": "plan", "over": "end"}});
    assert_eq!(read(plans, "plans"), [18, 18]);
}

/// Runs the study and returns the anchor's rows and the recorded events.
fn observed(
    manifest: &Manifest,
    modules: &[Module],
    events: &[&str],
    metrics: &[Json],
) -> (Vec<Json>, Json) {
    let study = json!({
        "manifest": "unused", "days": 42, "every": 21, "seeds": [1, 2, 3], "baseline": "base",
        "scenarios": [{"name": "base", "overrides": []}], "sweeps": [],
        "metrics": metrics, "events": events,
    });
    let experiment =
        Experiment::from_text(&study.to_string(), &manifest.to_text(), modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, modules).expect("runs")).unwrap();
    let rows = result["rows"].as_array().unwrap();
    let anchor = rows
        .iter()
        .filter(|r| r["metric"] == "anchor")
        .cloned()
        .collect();
    (anchor, result["events"].clone())
}

#[test]
fn a_run_with_every_series_metric_records_what_a_run_with_one_metric_does() {
    let anchor = json!({"name": "anchor", "total":
        {"entity_type": "household", "property": "money", "over": "end"}});
    let mut modules = catalogue();
    modules.push(stub(
        "demand_stub",
        Category::Behavior,
        "household_demand",
        2,
    ));
    modules.push(stub("money_stub", Category::Finance, "money", 1));
    let shopping = shopping_manifest();
    let swinging = swinging_manifest();
    let flow = |change: &str, extra: Json| {
        let mut spec = json!({"change": change, "entity_type": "household", "event": "sell"});
        spec.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        json!({"name": format!("flow_{change}"), "flow": spec})
    };
    let series_of_shopping = [
        json!({"name": "no_buyer", "count": "link", "where": {"property": "buyer", "null": true}}),
        json!({"name": "moved", "count": "link",
            "where": {"property": "buyer", "differs_from": "seller"}}),
        json!({"name": "plans", "values": {"entity_type": "household", "property": "plan"}}),
        json!({"name": "plan_total", "total":
            {"entity_type": "household", "property": "plan", "over": "end"}}),
        json!({"name": "price", "distribution": {"entity_type": "bakery", "property": "price"}}),
        flow("transferred", json!({"resource": "bread"})),
        flow(
            "increase",
            json!({"property": "money", "entity_type": "bakery"}),
        ),
    ];
    let with = |series: &[Json]| [std::slice::from_ref(&anchor), series].concat();

    let alone = observed(
        &shopping,
        &modules,
        &["sell", "consume"],
        std::slice::from_ref(&anchor),
    );
    let all = observed(
        &shopping,
        &modules,
        &["sell", "consume"],
        &with(&series_of_shopping),
    );
    assert!(!alone.0.is_empty());
    assert_eq!(alone.0, all.0);
    assert!(alone.1.as_array().is_some_and(|events| !events.is_empty()));
    assert_eq!(alone.1, all.1);

    let series_of_swinging = [
        json!({"name": "no_employer", "count": "worker", "where": {"property": "employer", "null": true}}),
        json!({"name": "changed", "count": "firm",
            "where": {"property": "price", "differs_from": "price_seen"}}),
        json!({"name": "sizes", "values": {"entity_type": "firm", "property": "price_seen"}}),
    ];
    let anchor = json!({"name": "anchor", "total":
        {"entity_type": "firm", "property": "price", "over": "end"}});
    let with = |series: &[Json]| [std::slice::from_ref(&anchor), series].concat();
    let alone = observed(&swinging, &catalogue(), &[], std::slice::from_ref(&anchor));
    let all = observed(&swinging, &catalogue(), &[], &with(&series_of_swinging));
    assert!(!alone.0.is_empty());
    assert_eq!(alone.0, all.0);
}

#[test]
fn a_where_or_values_metric_that_is_malformed_is_refused_with_its_own_error() {
    let refused = |metric: Json| {
        let study = json!({
            "manifest": "unused", "days": 21, "every": 21, "seeds": [1], "baseline": "base",
            "scenarios": [{"name": "base", "overrides": []}], "sweeps": [],
            "metrics": [metric],
        });
        Experiment::from_text(&study.to_string(), &manifest().to_text(), &catalogue())
            .expect_err("refused")
    };
    let count = |filter: Json| json!({"name": "m", "count": "firm", "where": filter});
    let bad_where = ExperimentError::BadWhere("m".to_string());
    let unknown = |property: &str| ExperimentError::UnknownProperty {
        entity_type: "firm".to_string(),
        property: property.to_string(),
    };

    // A where sets exactly one test.
    for filter in [
        json!({"property": "price", "at_least": 1, "null": true}),
        json!({"property": "price", "at_most": 1, "null": false}),
        json!({"property": "price", "null": true, "differs_from": "demand"}),
        json!({"property": "price", "at_least": 1, "differs_from": "demand"}),
        json!({"property": "price"}),
    ] {
        assert_eq!(refused(count(filter.clone())), bad_where, "{filter}");
    }

    // Both properties must exist.
    assert_eq!(
        refused(count(json!({"property": "nope", "null": true}))),
        unknown("nope")
    );
    assert_eq!(
        refused(count(json!({"property": "nope", "differs_from": "price"}))),
        unknown("nope")
    );
    assert_eq!(
        refused(count(json!({"property": "price", "differs_from": "nope"}))),
        unknown("nope")
    );

    // `values` is checked like `distribution`, and is one kind among the others.
    let values = |entity_type: &str, property: &str| json!({"name": "m", "values": {"entity_type": entity_type, "property": property}});
    assert_eq!(
        refused(values("nobody", "price")),
        ExperimentError::UnknownEntityType("nobody".to_string())
    );
    assert_eq!(refused(values("firm", "nope")), unknown("nope"));
    assert_eq!(
        refused(values("firm", "bonus")),
        ExperimentError::OptionalProperty {
            entity_type: "firm".to_string(),
            property: "bonus".to_string(),
        }
    );
    let mut both = values("firm", "price");
    both["count"] = json!("firm");
    assert_eq!(refused(both), ExperimentError::BadMetric("m".to_string()));
}

/// The shopping fixture with plans of 21, 42 and 21 (1, 2 and 1 goods a day, exactly, whatever
/// the per-household draw), B2 stocked with 100, and each bakery's `requested` (the units asked
/// of it each tick) added into `asked` by `adaptive_expectations` with `sum`, every month, `at`
/// the start.
fn demand_manifest() -> Manifest {
    let mut manifest = shopping_manifest();
    for (group, plan) in manifest.initial[..3].iter_mut().zip([21, 42, 21]) {
        group.values.retain(|(name, _)| name != "plan");
        group
            .values
            .push(("plan".to_string(), Value::Integer(plan).into()));
    }
    manifest.initial[4].stocks = vec![("bread".to_string(), 100)];
    manifest.absent.retain(|c| *c != Category::Information);
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap();
    bakery
        .properties
        .extend(["requested", "asked", "expected", "carry"].map(whole));
    let text = |value: &str| Value::String(value.to_string());
    manifest.modules[2]
        .parameters
        .push(("requested".to_string(), text("requested")));
    manifest.modules.push(used(
        "adaptive_expectations",
        &[
            ("agent", text("bakery")),
            ("observed", text("requested")),
            ("expected", text("expected")),
            ("carry", text("carry")),
            ("speed", Value::Integer(50)),
            ("every", text("month")),
            ("at", text("start")),
            ("sum", text("asked")),
        ],
    ));
    manifest
}

fn with_stubs() -> Vec<Module> {
    let mut modules = catalogue();
    modules.push(stub(
        "demand_stub",
        Category::Behavior,
        "household_demand",
        2,
    ));
    modules.push(stub("money_stub", Category::Finance, "money", 1));
    modules
}

#[test]
fn a_values_metric_reads_each_bakerys_units_asked_over_the_month() {
    // Each tick `requested` holds what was asked of the bakery that tick, after the affordability
    // cap and counting stock-outs: the least of what the buyer still wants and what its money buys.
    // `asked` (not `expected`, which is the lagged smoothed value, 50% toward the sum) is the
    // month's sum. `adaptive_expectations` runs in the information phase, before the market, so it
    // adds the previous tick's `requested`: at a month's end `asked` holds ticks 1 to 20 (tick 0
    // adds 0) in month 1 and ticks 21 to 41 in month 2.
    //
    // B1 (price 4, stock 6): H1 wants 1 a day with 100, then 76 in hand, and asks every day.
    // Month 1: ticks 1-20 give 20. Month 2: ticks 21-41 give 21.
    // B2 (price 8): H2 wants 2 a day from 100 money (16 a day) and asks 2 on days 1-6 (money 100
    // down to 4), then 0; H3 wants 1 a day from 20 and asks 1 on days 1 and 2 (20, 12, then 4),
    // then 0. Month 1: 12 + 2 = 14. In month 2 both have 4 left, under the price: 0.
    let modules = with_stubs();
    let asked = json!({"name": "asked", "values": {"entity_type": "bakery", "property": "asked"}});
    let rows = {
        let study = json!({
            "manifest": "unused", "days": 42, "every": 21, "seeds": [1, 2], "baseline": "base",
            "scenarios": [{"name": "base", "overrides": []}], "sweeps": [], "metrics": [asked],
        });
        let experiment =
            Experiment::from_text(&study.to_string(), &demand_manifest().to_text(), &modules)
                .expect("valid");
        let result: Json =
            serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
        result
    };
    let by_tick = |tick: u64| -> Vec<Json> {
        rows["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["metric"] == "asked" && r["tick"] == tick)
            .map(|r| r["value"].clone())
            .collect()
    };
    // The same on both seeds: plans are exact multiples of the month.
    assert_eq!(by_tick(21), [json!([20, 14]), json!([20, 14])]);
    assert_eq!(by_tick(42), [json!([21, 0]), json!([21, 0])]);

    // A list has no cross-seed summary: n is 0 and the statistics are null.
    let summaries: Vec<_> = rows["summaries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["metric"] == "asked")
        .collect();
    assert_eq!(summaries.len(), 2);
    for summary in summaries {
        assert_eq!(summary["n"], 0, "{summary}");
        assert!(
            summary["mean"].is_null() && summary["sd"].is_null(),
            "{summary}"
        );
    }
}

#[test]
fn a_where_comparing_properties_of_different_types_or_mixing_bounds_with_null_is_a_bad_where() {
    let refused = |entity_type: &str, filter: Json| {
        let study = json!({
            "manifest": "unused", "days": 21, "every": 21, "seeds": [1], "baseline": "base",
            "scenarios": [{"name": "base", "overrides": []}], "sweeps": [],
            "metrics": [{"name": "m", "count": entity_type, "where": filter}],
        });
        Experiment::from_text(&study.to_string(), &manifest().to_text(), &catalogue())
            .expect_err("refused")
    };
    let bad_where = ExperimentError::BadWhere("m".to_string());

    // (b) Two tests together are refused before the property's type is looked at.
    for (entity_type, filter) in [
        (
            "worker",
            json!({"property": "employer", "at_least": 0, "null": true}),
        ),
        (
            "worker",
            json!({"property": "employer", "at_most": 5, "null": false}),
        ),
        (
            "firm",
            json!({"property": "bonus", "at_least": 0, "null": true}),
        ),
    ] {
        assert_eq!(refused(entity_type, filter.clone()), bad_where, "{filter}");
    }

    // (a) A whole number is not compared with a reference, in either order.
    for filter in [
        json!({"property": "reservation_wage", "differs_from": "employer"}),
        json!({"property": "employer", "differs_from": "reservation_wage"}),
    ] {
        assert_eq!(refused("worker", filter.clone()), bad_where, "{filter}");
    }
}
