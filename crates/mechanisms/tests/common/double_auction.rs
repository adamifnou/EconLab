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
