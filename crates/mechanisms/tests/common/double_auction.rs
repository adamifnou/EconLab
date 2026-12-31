//! Manifests for the `double_auction` tests: buyers and sellers with limits, `fixed_money` beside it.

use econlab_kernel::{
    Calendar, EntityType, Property, Resource, ResourceNature, Value, ValueType, engine_version,
};
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse};

use super::{ALL_CATEGORIES, uses};

/// One starting group of traders: `count` of them, each with these limits and this money.
pub struct Traders {
    pub entity_type: &'static str,
    pub count: u32,
    pub limits: &'static str,
    pub money: i64,
}

pub fn buyers(count: u32, limits: &'static str, money: i64) -> Traders {
    Traders {
        entity_type: "buyer",
        count,
        limits,
        money,
    }
}

pub fn sellers(count: u32, limits: &'static str, money: i64) -> Traders {
    Traders {
        entity_type: "seller",
        count,
        limits,
        money,
    }
}

fn trader_type(name: &str) -> EntityType {
    let property = |name: &str, value_type, default: Value, mutable| Property {
        name: name.to_string(),
        value_type,
        optional: false,
        default: default.into(),
        unit: None,
        mutable,
    };
    let whole = ValueType::Integer {
        min: Some(0),
        max: None,
    };
    EntityType {
        name: name.to_string(),
        version: 1,
        properties: vec![
            property("money", whole.clone(), Value::Integer(0), true),
            property(
                "limits",
                ValueType::String,
                Value::String(String::new()),
                false,
            ),
            property(
                "surplus",
                ValueType::Integer {
                    min: None,
                    max: None,
                },
                Value::Integer(0),
                true,
            ),
        ],
    }
}

/// `rule` is `zi_constrained` or `zi_unconstrained`; groups start in the order given.
pub fn manifest(groups: &[Traders], rule: &str, lowest: i64, highest: i64) -> Manifest {
    let mut auction = uses("double_auction");
    auction.parameters = [
        ("buyer", Value::String("buyer".to_string())),
        ("seller", Value::String("seller".to_string())),
        ("units", Value::String("units".to_string())),
        ("money", Value::String("money".to_string())),
        ("limits", Value::String("limits".to_string())),
        ("surplus", Value::String("surplus".to_string())),
        ("rule", Value::Enumeration(rule.to_string())),
        ("lowest", Value::Integer(lowest)),
        ("highest", Value::Integer(highest)),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .to_vec();
    let mut money = uses("fixed_money");
    money.parameters = vec![("property".to_string(), Value::String("money".to_string()))];
    Manifest {
        name: "double auction".to_string(),
        purpose: None,
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![ModuleUse { ..money }, ModuleUse { ..auction }],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| !matches!(category, Category::Finance | Category::Allocation))
            .collect(),
        entity_types: vec![trader_type("buyer"), trader_type("seller")],
        resources: vec![Resource {
            name: "units".to_string(),
            unit: "unit".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: false,
            transferable: true,
            location_dependent: false,
        }],
        initial: groups
            .iter()
            .map(|group| EntityGroup {
                entity_type: group.entity_type.to_string(),
                count: group.count,
                values: vec![
                    ("money".to_string(), Value::Integer(group.money).into()),
                    (
                        "limits".to_string(),
                        Value::String(group.limits.to_string()).into(),
                    ),
                ],
                stocks: vec![],
            })
            .collect(),
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases: econlab_model::standard_phases(),
        seed: 1,
        rules: vec![],
    }
}

// ---- running and reading a market ----

use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Event};
use econlab_model::Model;

/// The paper's markets 1 to 5 (protocol 3.2) as starting groups; buyers hold plenty of money.
pub fn paper_market(number: u32) -> Vec<Traders> {
    const RICH: i64 = 1_000_000_000;
    let same =
        |buy: &'static str, sell: &'static str| vec![buyers(6, buy, RICH), sellers(6, sell, 0)];
    match number {
        1 => same("102 97 92 87 82 77", "34 46 58 70 82 94"),
        2 => same("117 105 93 81 69 57", "49 54 59 64 69 74"),
        3 => same("133 95 90", "90 95 100"),
        4 => same("180 175 170 164 159", "90 140 170 190 197"),
        5 => vec![
            buyers(1, "160 154 148 142 136 130", RICH),
            buyers(1, "158 152 146 140 134 128", RICH),
            buyers(1, "156 150 144 138 132", RICH),
            buyers(1, "126 126 126 126 126 126 126", RICH),
            buyers(2, "126 126 126 126 126 126", RICH),
            sellers(1, "96 102 108 114 120 126", 0),
            sellers(1, "98 104 110 116 122 128", 0),
            sellers(1, "100 106 112 118 124", 0),
            sellers(1, "130 130 130 130 130 130 130", 0),
            sellers(2, "130 130 130 130 130 130", 0),
        ],
        _ => panic!("no market {number}"),
    }
}

/// Replaces (or adds) a parameter of the `double_auction` use.
pub fn with_parameter(manifest: &mut Manifest, name: &str, value: Value) {
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "double_auction")
        .unwrap();
    used.parameters.retain(|(n, _)| n != name);
    used.parameters.push((name.to_string(), value));
}

/// One tick: its events, or the error that stopped it.
pub fn one_tick(model: &mut Model) -> Result<Vec<Event>, String> {
    model.step().map_err(|error| error.to_string())?;
    Ok(model.take_events())
}

/// Runs this many ticks, keeping every event; panics if a tick fails.
pub fn run_ticks(model: &mut Model, ticks: u32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..ticks {
        all.extend(one_tick(model).expect("the period runs"));
    }
    all
}

/// A trade read from its event: who, and the price the seller was paid.
pub struct Trade {
    pub tick: u64,
    pub buyer: EntityId,
    pub seller: EntityId,
    pub price: i64,
}

pub fn trades(events: &[Event]) -> Vec<Trade> {
    events
        .iter()
        .filter(|event| event.info.kind == "trade")
        .map(|event| {
            let (mut from, mut to, mut price) = (None, None, None);
            for change in &event.changes {
                match change {
                    Change::Transferred {
                        from: f,
                        to: t,
                        resource,
                        amount: 1,
                    } if resource == "units" => (from, to) = (Some(*f), Some(*t)),
                    _ => {}
                }
            }
            for change in &event.changes {
                if let Change::Property {
                    entity,
                    name,
                    before: Value::Integer(before),
                    after: Value::Integer(after),
                } = change
                    && name == "money"
                    && Some(*entity) == from
                {
                    price = Some(after - before);
                }
            }
            Trade {
                tick: event.info.tick,
                buyer: to.expect("a unit goes to the buyer"),
                seller: from.expect("a unit comes from the seller"),
                price: price.expect("the seller is paid"),
            }
        })
        .collect()
}

/// Every trader's limits, in trading order.
pub fn limits_of(model: &Model) -> BTreeMap<EntityId, Vec<i64>> {
    model
        .world()
        .entity_ids()
        .map(|id| {
            let Ok(Value::String(text)) = model.world().property(id, "limits") else {
                panic!("limits of {id:?}");
            };
            let numbers = text.split(' ').filter(|s| !s.is_empty());
            (id, numbers.map(|s| s.parse().unwrap()).collect())
        })
        .collect()
}

/// A trade with the value and cost of the units it moved: the k-th unit a trader trades in a
/// period has its k-th limit.
pub struct Row {
    pub price: i64,
    pub value: i64,
    pub cost: i64,
}

pub fn rows(limits: &BTreeMap<EntityId, Vec<i64>>, trades: &[Trade]) -> Vec<Row> {
    let mut done: BTreeMap<(u64, EntityId), usize> = BTreeMap::new();
    trades
        .iter()
        .map(|trade| {
            let mut next = |id: EntityId| {
                let k = done.entry((trade.tick, id)).or_insert(0);
                *k += 1;
                limits[&id][*k - 1]
            };
            Row {
                price: trade.price,
                value: next(trade.buyer),
                cost: next(trade.seller),
            }
        })
        .collect()
}

/// The money of every entity that has any, added up.
pub fn all_money(model: &Model) -> i64 {
    let world = model.world();
    world
        .entity_ids()
        .filter_map(|id| match world.property(id, "money") {
            Ok(Value::Integer(n)) => Some(n),
            _ => None,
        })
        .sum()
}
