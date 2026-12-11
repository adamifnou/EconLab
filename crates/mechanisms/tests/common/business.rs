//! A world for the `business` tests: one bakery with an owner household and a state, run by
//! `posted_prices`, `recipe` and `business`.
//!
//! Entities are created in this order: the household (the owner), the bakery, the state.

use econlab_kernel::{EntityType, Property, Resource, ResourceNature, Value, ValueType};
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse};

use super::{market_manifest, set_parameter, uses};

/// What the one bakery starts with.
pub struct Bakery {
    pub money: i64,
    pub bread: i64,
    pub capital: i64,
}

/// Parameters of `business`; the rest are fixed: wear 0, founding 0, close_below 0, stake 1.
pub struct Plan {
    pub hours_per_capital: i64,
    pub labour_per_capital: i64,
    pub invest: i64,
}

pub fn business_manifest(plan: &Plan, bakery: &Bakery) -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let mut manifest = market_manifest(1, 1, 1, &[], &[]);
    set_parameter(
        &mut manifest,
        "posted_prices",
        "hiring",
        Value::String("hiring".to_string()),
    );
    manifest.modules = vec![
        uses("demand_stub"),
        uses("money_stub"),
        ModuleUse {
            id: "recipe".to_string(),
            version: 1,
            parameters: vec![
                text("producer", "bakery"),
                text("labour", "labour"),
                text("good", "bread"),
                whole("labour_per_batch", 2),
                whole("good_per_batch", 1),
            ],
        },
        manifest.modules.remove(2),
        ModuleUse {
            id: "business".to_string(),
            version: 1,
            parameters: vec![
                text("producer", "bakery"),
                text("owner", "household"),
                text("recipient", "state"),
                text("labour", "labour"),
                text("good", "bread"),
                text("capital", "capital"),
                text("money", "money"),
                whole("hours_per_capital", plan.hours_per_capital),
                whole("labour_per_capital", plan.labour_per_capital),
                whole("invest", plan.invest),
                whole("wear", 0),
                whole("keep_per_hour", 1),
                whole("close_below", 0),
                whole("stake", 1),
                whole("founding", 0),
                text("every", "day"),
            ],
        },
    ];
    manifest
        .absent
        .retain(|category| *category != Category::Production && *category != Category::Ownership);
    manifest.resources.push(Resource {
        name: "capital".to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    let money = manifest.entity_types[1]
        .properties
        .iter()
        .find(|property| property.name == "money")
        .unwrap()
        .clone();
    let bakery_type = &mut manifest.entity_types[1];
    bakery_type.properties.push(Property {
        name: "owner".to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null,
        unit: None,
        mutable: true,
    });
    bakery_type.properties.push(Property {
        name: "hiring".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0),
        unit: None,
        mutable: true,
    });
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![money],
    });
    let mut stocks = vec![];
    for (resource, amount) in [("bread", bakery.bread), ("capital", bakery.capital)] {
        if amount > 0 {
            stocks.push((resource.to_string(), amount));
        }
    }
    manifest.initial = vec![
        EntityGroup {
            entity_type: "household".to_string(),
            count: 1,
            values: vec![whole("money", 0)],
            stocks: vec![],
        },
        EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![whole("money", bakery.money)],
            stocks,
        },
        EntityGroup {
            entity_type: "state".to_string(),
            count: 1,
            values: vec![whole("money", 0)],
            stocks: vec![],
        },
    ];
    manifest
}

/// The same world, where the household offers this many hours of labour on day 1.
pub fn offering(mut manifest: Manifest, hours: i64) -> Manifest {
    manifest.modules.push(uses("labour_supply"));
    manifest.initial[0]
        .values
        .push(("hours".to_string(), Value::Integer(hours)));
    manifest
}

/// The same world with this `wear` and seed.
pub fn wearing(mut manifest: Manifest, wear: i64, seed: u64) -> Manifest {
    set_parameter(&mut manifest, "business", "wear", Value::Integer(wear));
    manifest.seed = seed;
    manifest
}
