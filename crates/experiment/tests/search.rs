//! Goods search in `adjusting_prices` over many seeds, paired by seed: fewer known sellers leave
//! prices more dispersed, and a higher switching threshold makes customer relationships last.
//!
//! No demand or money module works with `adjusting_prices` yet, so test-only stand-ins provide
//! the interfaces and a `day` module tops households' money and bakeries' bread up every day.

use econlab_kernel::{EntityId, Process, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{
    Category, Description, EntityGroup, Interface, Manifest, Model, Module, ModuleUse,
};

const SEEDS: u64 = 50;
/// P[Bin(50, 1/2) >= 33] is about 0.0077, under 0.01; P[>= 32] is about 0.016. Ties count against.
const POSITIVE_NEEDED: usize = 33;
const HOUSEHOLDS: i64 = 40;
const BAKERIES: i64 = 10;
const DAYS: u64 = 200;
/// The last days over which the dispersion of prices is averaged.
const LAST: u64 = 50;

fn stub(id: &str, category: Category, provides: Interface) -> Module {
    Module {
        id: id.to_string(),
        version: 1,
        categories: vec![category],
        provides: vec![provides],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![],
        description: Description::default(),
        repeatable: false,
        install: |_| Ok(()),
    }
}

/// Every day, before the market: each household holds 1,000 and wants 1 loaf, and each bakery
/// holds 3 loaves (30 for 40 wanted, so some sellers sell out and some do not).
fn day() -> Module {
    Module {
        id: "day".to_string(),
        version: 1,
        categories: vec![],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![],
        description: Description::default(),
        repeatable: false,
        install: |setup| {
            setup.add_process(Process {
                name: "day".to_string(),
                phase: "demographics".to_string(),
                every: "day".to_string(),
                offset: 0,
                run: Box::new(|tick| {
                    let ids: Vec<EntityId> = tick.entity_ids().collect();
                    let mut tx = tick.begin("day", None, &[], &[])?;
                    for id in ids {
                        match tx.type_name(id)? {
                            "household" => {
                                tx.set_property(id, "money", Value::Integer(1_000))?;
                                tx.set_property(id, "wanted", Value::Integer(1))?;
                            }
                            "bakery" => {
                                let held = tx.stock(id, "bread")?;
                                if held < 3 {
                                    tx.add(id, "bread", 3 - held)?;
                                }
                            }
                            _ => {}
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

fn modules() -> Vec<Module> {
    let mut modules = catalogue();
    modules.push(stub(
        "demand_stub",
        Category::Behavior,
        Interface {
            name: "household_demand".to_string(),
            version: 2,
        },
    ));
    modules.push(stub(
        "money_stub",
        Category::Finance,
        Interface {
            name: "money".to_string(),
            version: 1,
        },
    ));
    modules.push(day());
    modules
}

fn rate(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(1),
            max: None,
        },
        optional: false,
        default: Value::Integer(1).into(),
        unit: None,
        mutable: true,
    }
}

fn reference(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

/// Forty households and ten bakeries whose prices all start at 100 and move 5% a day;
/// each household knows `known` bakeries and switches to a cheaper one it finds only if the gap
/// is above `switch_ppm`.
fn manifest(seed: u64, known: i64, switch_ppm: i64) -> Manifest {
    let mut manifest = money_village();
    let used = |id: &str, parameters: Vec<(&str, Value)>| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: parameters
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    };
    let text = |name: &'static str, value: &str| (name, Value::String(value.to_string()));
    let whole = |name: &'static str, value: i64| (name, Value::Integer(value));
    manifest.modules = vec![
        used("demand_stub", vec![]),
        used("money_stub", vec![]),
        used(
            "adjusting_prices",
            vec![
                text("household", "household"),
                text("producer", "bakery"),
                text("labour", "labour"),
                text("good", "bread"),
                text("money", "money"),
                whole("wage_change", 0),
                whole("price_change", 5),
                text("link", "link"),
                whole("known", known),
                whole("switch_ppm", switch_ppm),
            ],
        ),
        used("day", vec![]),
    ];
    manifest.absent = vec![
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ];
    for (entity_type, name) in [("household", "wage"), ("bakery", "price")] {
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == entity_type)
            .unwrap()
            .properties
            .push(rate(name));
    }
    manifest.entity_types.push(econlab_kernel::EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    manifest.initial = vec![EntityGroup {
        entity_type: "household".to_string(),
        count: u32::try_from(HOUSEHOLDS).unwrap(),
        values: vec![
            whole("wanted", 1),
            whole("money", 1_000),
            whole("hours", 0),
            whole("wage", 1),
        ],
        stocks: vec![],
    }];
    for _ in 0..BAKERIES {
        manifest.initial.push(EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![whole("money", 0), whole("price", 100)],
            stocks: vec![("bread".to_string(), 3)],
        });
    }
    manifest.seed = seed;
    manifest
}

struct Outcome {
    /// The coefficient of variation of the bakeries' prices, averaged over the last `LAST` days.
    price_cv: f64,
    /// How many times a link changed its seller over the run.
    switches: i64,
}

fn run(seed: u64, known: i64, switch_ppm: i64) -> Outcome {
    let mut model = Model::start(manifest(seed, known, switch_ppm), &modules()).unwrap();
    let kind = |model: &Model, name: &str| -> Vec<EntityId> {
        model
            .world()
            .entity_ids()
            .filter(|id| model.world().type_name(*id) == Ok(name))
            .collect()
    };
    let bakeries = kind(&model, "bakery");
    let seller = |model: &Model, link| model.world().property(link, "seller");
    let (mut cv, mut switches) = (0.0, 0);
    let mut before: Vec<(EntityId, Value)> = vec![];
    for day in 1..=DAYS {
        model.step().unwrap();
        let links = kind(&model, "link");
        let now: Vec<_> = links
            .iter()
            .map(|link| (*link, seller(&model, *link).unwrap()))
            .collect();
        switches += now
            .iter()
            .filter(|(link, to)| before.iter().any(|(l, from)| l == link && from != to))
            .count() as i64;
        before = now;
        if day > DAYS - LAST {
            let prices: Vec<f64> = bakeries
                .iter()
                .map(|b| match model.world().property(*b, "price") {
                    Ok(Value::Integer(p)) => p as f64,
                    other => panic!("{other:?}"),
                })
                .collect();
            let mean = prices.iter().sum::<f64>() / prices.len() as f64;
            let variance =
                prices.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / prices.len() as f64;
            cv += variance.sqrt() / mean / LAST as f64;
        }
    }
    Outcome {
        price_cv: cv,
        switches,
    }
}

#[test]
fn fewer_known_sellers_leave_more_price_dispersion_at_p_below_0_01_over_50_seeds() {
    let pairs: Vec<(f64, f64)> = (1..=SEEDS)
        .map(|seed| (run(seed, 2, 0).price_cv, run(seed, 8, 0).price_cv))
        .collect();
    let positive = pairs.iter().filter(|(few, many)| few > many).count();
    assert!(
        positive >= POSITIVE_NEEDED,
        "{positive} of {SEEDS} seeds; {pairs:?}"
    );
}

#[test]
fn a_higher_switching_threshold_gives_fewer_switches_and_so_longer_relationships_at_p_below_0_01_over_50_seeds()
 {
    let pairs: Vec<(i64, i64)> = (1..=SEEDS)
        .map(|seed| (run(seed, 3, 0).switches, run(seed, 3, 100_000).switches))
        .collect();
    let positive = pairs.iter().filter(|(free, sticky)| free > sticky).count();
    assert!(
        positive >= POSITIVE_NEEDED,
        "{positive} of {SEEDS} seeds; {pairs:?}"
    );
}
