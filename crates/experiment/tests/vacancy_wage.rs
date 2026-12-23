//! The module `vacancy_wage` over many seeds: more open vacancies, a higher mean wage.

use econlab_experiment::{Experiment, run};
use econlab_kernel::{EntityType, Period, Process, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, Description, EntityGroup, Manifest, Module, ModuleUse, Parameter};
use serde_json::{Value as Json, json};

const FIRMS: u32 = 40;
const START_WAGE: i64 = 1_000_000;
const SEEDS: u64 = 50;
/// P[Bin(50, 1/2) >= 33] is about 0.0077, under 0.01; P[>= 32] is about 0.016. Ties count against.
const POSITIVE_NEEDED: usize = 33;

/// A test-only stand-in for hiring, which does not exist yet: on the first tick it opens one
/// vacancy at the first `open_pct` percent of the firms, and they stay open for the whole run.
fn demand() -> Module {
    Module {
        id: "demand".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![Parameter {
            name: "open_pct".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(100),
            },
            default: None,
            unit: None,
            per_agent: false,
        }],
        description: Description::default(),
        install: |setup| {
            let Some(Value::Integer(open_pct)) = setup.parameter("open_pct").cloned() else {
                return Err("open_pct must be a whole number".into());
            };
            setup.add_process(Process {
                name: "demand".to_string(),
                phase: "policy".to_string(),
                every: "day".to_string(),
                offset: 0,
                run: Box::new(move |tick| {
                    if tick.number() != 1 {
                        return Ok(());
                    }
                    let firms: Vec<_> = tick
                        .entity_ids()
                        .filter(|id| tick.property(*id, "vacancies").is_ok())
                        .collect();
                    let open = firms.len() * usize::try_from(open_pct)? / 100;
                    let mut tx = tick.begin("demand", None, &[], &[])?;
                    for firm in &firms[..open] {
                        tx.set_property(*firm, "vacancies", Value::Integer(1))?;
                    }
                    tx.commit()?;
                    Ok(())
                }),
            });
            Ok(())
        },
    }
}

/// 40 firms paying 1,000,000 under `vacancy_wage` (δ = 1.9%, γ = 6, monthly) and `demand`.
fn model() -> String {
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
    manifest.modules = vec![
        used(
            "vacancy_wage",
            vec![
                text("firm", "firm"),
                text("every", "month"),
                ("delta_ppm".to_string(), Value::Integer(19_000)),
                ("gamma".to_string(), Value::Integer(6)),
            ],
        ),
        used("demand", vec![("open_pct".to_string(), Value::Integer(0))]),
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
    manifest.to_text()
}

/// Mean firm wage after 20 months, per seed, with this share of firms holding a vacancy in the
/// baseline and in the treatment.
fn mean_wages() -> (Vec<f64>, Vec<f64>) {
    let open = |name: &str, pct: i64| {
        json!({"name": name, "overrides": [
            {"module": "demand", "parameter": "open_pct", "value": {"Integer": pct}},
        ]})
    };
    let seeds: Vec<u64> = (1..=SEEDS).collect();
    let study = json!({
        "manifest": "unused",
        "days": 420,
        "every": 420,
        "seeds": seeds,
        "baseline": "baseline",
        "scenarios": [open("baseline", 25), open("treated", 50)],
        "sweeps": [],
        "metrics": [{"name": "wage", "distribution": {"entity_type": "firm", "property": "wage"}}],
    });
    let mut modules = catalogue();
    modules.push(demand());
    let experiment = Experiment::from_text(&study.to_string(), &model(), &modules).expect("valid");
    let result: Json = serde_json::from_str(&run(&experiment, &modules).expect("runs")).unwrap();
    let mean = |scenario: &str, seed: u64| -> f64 {
        result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["scenario"] == scenario && row["seed"] == seed && row["metric"] == "wage.mean"
            })
            .unwrap_or_else(|| panic!("no wage.mean row for {scenario}, seed {seed}"))["value"]
            .as_f64()
            .unwrap()
    };
    (
        (1..=SEEDS).map(|seed| mean("baseline", seed)).collect(),
        (1..=SEEDS).map(|seed| mean("treated", seed)).collect(),
    )
}

/// Checks only the direction of the rule: vacancies are set directly and never fill, and both runs
/// share their draws, so the extra firms with a vacancy raise where they would otherwise cut. That
/// wages respond to labour demand (rise until vacancies fill) belongs to ticket 62 and the docking
/// run. Vacancies at a quarter of the firms against a half of them, from the first day.
#[test]
fn a_permanent_rise_in_labour_demand_raises_the_mean_wage_at_p_below_0_01_over_50_seeds() {
    let (baseline, treated) = mean_wages();
    let positive = baseline.iter().zip(&treated).filter(|(b, t)| t > b).count();
    assert!(positive >= POSITIVE_NEEDED, "{positive} of {SEEDS} seeds");
}
