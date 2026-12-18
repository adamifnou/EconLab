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
    let held = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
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
        default: Value::Null.into(),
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
        default: Value::Integer(0).into(),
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
            values: vec![held("money", 0)],
            stocks: vec![],
        },
        EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![held("money", bakery.money)],
            stocks,
        },
        EntityGroup {
            entity_type: "state".to_string(),
            count: 1,
            values: vec![held("money", 0)],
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
        .push(("hours".to_string(), Value::Integer(hours).into()));
    manifest
}

/// The same world with this `wear` and seed.
pub fn wearing(mut manifest: Manifest, wear: i64, seed: u64) -> Manifest {
    set_parameter(&mut manifest, "business", "wear", Value::Integer(wear));
    manifest.seed = seed;
    manifest
}

pub struct Terms {
    pub invest: i64,
    pub wear: i64,
    pub founding: i64,
    pub keep_per_hour: i64,
    pub capital: i64,
}

/// The ticket's measured parameters: stake 750, close_below 1, hours_per_capital 8,
/// labour_per_capital 40, every day, and a starting bakery of capital 10.
pub const MEASURED: Terms = Terms {
    invest: 25,
    wear: 100,
    founding: 2_000,
    keep_per_hour: 75,
    capital: 10,
};

/// The village with `business`: the bakery is owned by the first household, a state is the
/// recipient (created last), and the labour market is capped by the bakery's `hiring`.
pub fn with_business(mut manifest: Manifest, terms: &Terms) -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let held = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let market = if manifest.modules.iter().any(|m| m.id == "posted_prices") {
        "posted_prices"
    } else {
        "adjusting_prices"
    };
    set_parameter(
        &mut manifest,
        market,
        "hiring",
        Value::String("hiring".into()),
    );
    manifest.modules.push(ModuleUse {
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
            whole("hours_per_capital", 8),
            whole("labour_per_capital", 40),
            whole("invest", terms.invest),
            whole("wear", terms.wear),
            whole("keep_per_hour", terms.keep_per_hour),
            whole("close_below", 1),
            whole("stake", 750),
            whole("founding", terms.founding),
            text("every", "day"),
        ],
    });
    manifest
        .absent
        .retain(|category| *category != Category::Ownership);
    manifest.resources.push(Resource {
        name: "capital".to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "bakery")
        .unwrap();
    let money = bakery
        .properties
        .iter()
        .find(|p| p.name == "money")
        .unwrap()
        .clone();
    let mut reference = money.clone();
    reference.name = "owner".to_string();
    reference.value_type = ValueType::Reference;
    reference.optional = true;
    reference.default = Value::Null.into();
    let mut hiring = money.clone();
    hiring.name = "hiring".to_string();
    bakery.properties.extend([reference, hiring]);
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![money],
    });
    let bakery = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "bakery")
        .unwrap();
    bakery.values.push((
        "owner".to_string(),
        Value::Reference(super::population::id(0)).into(),
    ));
    bakery.stocks.push(("capital".to_string(), terms.capital));
    manifest.initial.push(EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![held("money", 0)],
        stocks: vec![],
    });
    manifest
}

/// Ticket 14's village, each household eating `each_eats`, with a new business's price at 150.
pub fn adjusting_with_business(each_eats: i64, seed: u64) -> Manifest {
    let mut manifest = with_business(super::adjusting_village(each_eats, 75, 150), &MEASURED);
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "bakery")
        .unwrap();
    bakery
        .properties
        .iter_mut()
        .find(|p| p.name == "price")
        .unwrap()
        .default = Value::Integer(150).into();
    manifest.seed = seed;
    manifest
}
