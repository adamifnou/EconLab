//! The module `inventory_pricing` over many seeds, paired by seed: a wider band means fewer price
//! changes, and a lasting rise in demand raises prices and employment.
//!
//! No goods or labour market works with `employment` yet (ticket 40), so a test-only stand-in
//! `market` produces, sells and hires.

use std::collections::BTreeMap;

use econlab_kernel::{EntityId, EntityType, Period, Process, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{
    Category, Description, EntityGroup, Manifest, Model, Module, ModuleUse, Parameter,
};

const SEEDS: u64 = 50;
const FIRMS: u32 = 20;
const MONTH: u64 = 21;
/// A worker makes one good a day. A wage of 2,100 then puts the unit cost at 100.
const OUTPUT: i64 = 21;
const WAGE: i64 = 2_100;
const MEAN_SALES: i64 = 10;
const MONTHS: u64 = 24;
/// One-sided p < 0.01 for a standard normal.
const Z_NEEDED: f64 = 2.3263;

/// A test-only stand-in for the goods and labour markets. Each day every firm makes one good for
/// each linked worker, sells up to a random request (0 to twice its mean, keyed by firm and
/// tick) from stock, and links one unemployed worker if it has a vacancy. On a month's last day
/// it writes the month's requests to `demand`. From tick `from_tick` the mean is `boost_pct`
/// percent of its starting value.
fn market() -> Module {
    let whole = |name: &str| Parameter {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    };
    Module {
        id: "market".to_string(),
        version: 1,
        categories: vec![],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![whole("boost_pct"), whole("from_tick")],
        description: Description::default(),
        repeatable: false,
        install: |setup| {
            let (Some(Value::Integer(boost)), Some(Value::Integer(from))) = (
                setup.parameter("boost_pct").cloned(),
                setup.parameter("from_tick").cloned(),
            ) else {
                return Err("boost_pct and from_tick must be whole numbers".into());
            };
            setup.add_process(Process {
                name: "market".to_string(),
                phase: "allocation".to_string(),
                every: "day".to_string(),
                offset: 0,
                run: Box::new(move |tick| {
                    let now = i64::try_from(tick.number())?;
                    let firms: Vec<EntityId> = tick
                        .entity_ids()
                        .filter(|id| tick.property(*id, "vacancies").is_ok())
                        .collect();
                    let workers: Vec<EntityId> = tick
                        .entity_ids()
                        .filter(|id| tick.property(*id, "employer").is_ok())
                        .collect();
                    let sales = tick.random("sales");
                    let mut tx = tick.begin("market", None, &[], &[])?;
                    let mut staff: BTreeMap<EntityId, i64> = BTreeMap::new();
                    let mut free = vec![];
                    for worker in workers {
                        match tx.property(worker, "employer")? {
                            Value::Reference(firm) => *staff.entry(firm).or_default() += 1,
                            _ => free.push(worker),
                        }
                    }
                    let whole = |tx: &econlab_kernel::Transaction<'_>, id, name| match tx
                        .property(id, name)
                    {
                        Ok(Value::Integer(n)) => Ok(n),
                        other => Err(format!("{name}: {other:?}")),
                    };
                    for firm in firms {
                        if let Some(made) = staff.get(&firm) {
                            tx.add(firm, "bread", *made)?;
                        }
                        let mean =
                            whole(&tx, firm, "mean")? * if now >= from { boost } else { 100 } / 100;
                        let request = sales.for_entity(firm).between(0, 2 * mean)?;
                        let sold = request.min(tx.stock(firm, "bread")?);
                        if sold > 0 {
                            tx.remove(firm, "bread", sold)?;
                        }
                        let mut asked = whole(&tx, firm, "requested")? + request;
                        if now % i64::try_from(MONTH)? == 0 {
                            tx.set_property(firm, "demand", Value::Integer(asked))?;
                            asked = 0;
                        }
                        tx.set_property(firm, "requested", Value::Integer(asked))?;
                        let vacancies = whole(&tx, firm, "vacancies")?;
                        if vacancies > 0 && !free.is_empty() {
                            tx.set_property(free.remove(0), "employer", Value::Reference(firm))?;
                            tx.set_property(firm, "vacancies", Value::Integer(vacancies - 1))?;
                        }
                    }
                    tx.commit()?;
                    Ok(())
                }),
            });
            Ok(())
        },
    }
}

fn manifest() -> Manifest {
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
    let number = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let used = |id: &str, parameters| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters,
    };
    let mut manifest: Manifest = village();
    manifest.modules = vec![
        used(
            "inventory_pricing",
            vec![
                text("worker", "worker"),
                text("firm", "firm"),
                text("good", "bread"),
                text("demand", "demand"),
                text("every", "month"),
                text("at", "start"),
                number("lower_band_ppm", 250_000),
                number("upper_band_ppm", 1_000_000),
                number("lower_bound_ppm", 1_025_000),
                number("upper_bound_ppm", 1_150_000),
                number("output", OUTPUT),
                number("raise_ppm", 20_000),
                number("cut_ppm", 20_000),
            ],
        ),
        used(
            "market",
            vec![number("boost_pct", 100), number("from_tick", 0)],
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
        ticks: MONTH,
    }];
    manifest.entity_types = vec![
        EntityType {
            name: "firm".to_string(),
            version: 1,
            properties: ["wage", "vacancies", "price", "demand", "mean", "requested"]
                .map(whole)
                .to_vec(),
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![Property {
                name: "employer".to_string(),
                value_type: ValueType::Reference,
                optional: true,
                default: Value::Null.into(),
                unit: None,
                mutable: true,
            }],
        },
    ];
    manifest.initial = vec![EntityGroup {
        entity_type: "firm".to_string(),
        count: FIRMS,
        values: vec![
            ("wage".to_string(), Value::Integer(WAGE).into()),
            ("price".to_string(), Value::Integer(110).into()),
            ("demand".to_string(), Value::Integer(MEAN_SALES * 21).into()),
            ("mean".to_string(), Value::Integer(MEAN_SALES).into()),
        ],
        stocks: vec![("bread".to_string(), MEAN_SALES * 21 / 2)],
    }];
    // Ten workers for each firm to start with, and as many again out of work.
    for firm in 0..FIRMS {
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 10,
            values: vec![(
                "employer".to_string(),
                Value::Reference(id(u64::from(firm))).into(),
            )],
            stocks: vec![],
        });
    }
    manifest.initial.push(EntityGroup {
        entity_type: "worker".to_string(),
        count: 10 * FIRMS,
        values: vec![],
        stocks: vec![],
    });
    manifest
}

fn set(manifest: &mut Manifest, module: &str, name: &str, value: i64) {
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == module)
        .unwrap();
    used.parameters.retain(|(known, _)| known != name);
    used.parameters
        .push((name.to_string(), Value::Integer(value)));
}

struct Outcome {
    /// Firm-days on which the price differed from the day before, as a share of all firm-days.
    changed: f64,
    /// The mean price over firms, averaged over every day after the shock (months 7 to 24).
    mean_price: f64,
    employed: f64,
}

/// One run of `MONTHS` months. The bands are the upper one, in ppm; demand is `boost_pct` percent
/// of its start from the end of month 6.
fn run(seed: u64, upper_band_ppm: i64, boost_pct: i64) -> Outcome {
    let mut manifest = manifest();
    manifest.seed = seed;
    set(
        &mut manifest,
        "inventory_pricing",
        "upper_band_ppm",
        upper_band_ppm,
    );
    set(&mut manifest, "market", "boost_pct", boost_pct);
    set(&mut manifest, "market", "from_tick", 6 * MONTH as i64);
    let mut modules = catalogue();
    modules.push(market());
    let mut model = Model::start(manifest, &modules).unwrap();
    let price =
        |model: &Model, firm: u32| match model.world().property(id(u64::from(firm)), "price") {
            Ok(Value::Integer(p)) => p,
            other => panic!("{other:?}"),
        };
    let mut before: Vec<i64> = (0..FIRMS).map(|firm| price(&model, firm)).collect();
    let mut changes = 0;
    let (mut after_shock, mut days) = (0.0, 0);
    for day in 1..=MONTHS * MONTH {
        model.step().unwrap();
        for firm in 0..FIRMS {
            let now = price(&model, firm);
            changes += i64::from(now != before[firm as usize]);
            before[firm as usize] = now;
        }
        if day > 6 * MONTH {
            after_shock += before.iter().sum::<i64>() as f64 / f64::from(FIRMS);
            days += 1;
        }
    }
    let employed = model
        .world()
        .entity_ids()
        .filter(|id| {
            matches!(
                model.world().property(*id, "employer"),
                Ok(Value::Reference(_))
            )
        })
        .count();
    Outcome {
        changed: changes as f64 / (f64::from(FIRMS) * (MONTHS * MONTH) as f64),
        mean_price: after_shock / f64::from(days),
        employed: employed as f64,
    }
}

/// z of the one-sided Wilcoxon signed-rank test that the paired differences are mostly above 0,
/// by the normal approximation: zero differences are dropped, tied absolute differences share
/// their average rank, and the variance has the tie correction.
fn wilcoxon_z(differences: &[f64]) -> f64 {
    let mut kept: Vec<f64> = differences.iter().copied().filter(|d| *d != 0.0).collect();
    kept.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    let n = kept.len() as f64;
    let (mut positive, mut ties) = (0.0, 0.0);
    let mut start = 0;
    while start < kept.len() {
        let mut end = start;
        while end < kept.len() && kept[end].abs() == kept[start].abs() {
            end += 1;
        }
        let rank = (start + 1 + end) as f64 / 2.0;
        positive += kept[start..end].iter().filter(|d| **d > 0.0).count() as f64 * rank;
        let size = (end - start) as f64;
        ties += size * size * size - size;
        start = end;
    }
    let variance = n * (n + 1.0) * (2.0 * n + 1.0) / 24.0 - ties / 48.0;
    (positive - n * (n + 1.0) / 4.0) / variance.sqrt()
}

#[test]
fn a_wider_band_lowers_the_share_of_firm_days_with_a_price_change_at_p_below_0_01_over_50_seeds() {
    // The upper edge of the band at 1.0 times expected demand, against 2.0 times.
    let differences: Vec<f64> = (1..=SEEDS)
        .map(|seed| run(seed, 1_000_000, 100).changed - run(seed, 2_000_000, 100).changed)
        .collect();
    let z = wilcoxon_z(&differences);
    assert!(z > Z_NEEDED, "z = {z}; differences {differences:?}");
}

#[test]
fn a_lasting_rise_in_demand_raises_the_mean_price_and_employment_at_p_below_0_01_over_50_seeds() {
    let pairs: Vec<(Outcome, Outcome)> = (1..=SEEDS)
        .map(|seed| (run(seed, 1_000_000, 100), run(seed, 1_000_000, 150)))
        .collect();
    let price: Vec<f64> = pairs
        .iter()
        .map(|(b, t)| t.mean_price - b.mean_price)
        .collect();
    let jobs: Vec<f64> = pairs.iter().map(|(b, t)| t.employed - b.employed).collect();
    let (z_price, z_jobs) = (wilcoxon_z(&price), wilcoxon_z(&jobs));
    assert!(
        z_price > Z_NEEDED,
        "price z = {z_price}; differences {price:?}"
    );
    assert!(
        z_jobs > Z_NEEDED,
        "employment z = {z_jobs}; differences {jobs:?}"
    );
}

fn id(number: u64) -> EntityId {
    serde_json::from_value(serde_json::json!(number)).unwrap()
}
