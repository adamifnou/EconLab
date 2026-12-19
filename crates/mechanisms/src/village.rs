//! The smallest complete economy: work, production, sharing and eating, with and without money.

use econlab_kernel::{
    Calendar, EntityType, Property, Resource, ResourceNature, Value, ValueType, engine_version,
};
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse, standard_phases};

/// The smallest complete economy: work, production, sharing and eating, without money.
pub fn village() -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let used = |id: &str, version, parameters: Vec<(String, Value)>| ModuleUse {
        id: id.to_string(),
        version,
        parameters,
    };

    let count = |name: &str, mutable: bool| Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable,
    };
    let resource = |name: &str, unit: &str, nature, storable| Resource {
        name: name.to_string(),
        unit: unit.to_string(),
        nature,
        storable,
        transformable: true,
        transferable: true,
        location_dependent: false,
    };
    let mut phases = standard_phases();
    phases.push("consumption".to_string());

    Manifest {
        name: "village".to_string(),
        purpose: None,
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![
            used(
                "subsistence",
                2,
                vec![
                    text("household", "household"),
                    text("labour", "labour"),
                    text("good", "bread"),
                ],
            ),
            used(
                "recipe",
                1,
                vec![
                    text("producer", "bakery"),
                    text("labour", "labour"),
                    text("good", "bread"),
                    whole("labour_per_batch", 8),
                    whole("good_per_batch", 4),
                ],
            ),
            used(
                "administrative_allocation",
                2,
                vec![
                    text("household", "household"),
                    text("producer", "bakery"),
                    text("labour", "labour"),
                    text("good", "bread"),
                ],
            ),
        ],
        absent: vec![
            Category::Information,
            Category::Demographics,
            Category::Finance,
            Category::Ownership,
            Category::Institutions,
            Category::ExternalSector,
        ],
        entity_types: vec![
            EntityType {
                name: "household".to_string(),
                version: 1,
                properties: vec![
                    count("need", false),
                    count("hours", false),
                    count("wanted", true),
                    count("urgent", true),
                    count("unmet", true),
                ],
            },
            EntityType {
                name: "bakery".to_string(),
                version: 1,
                properties: vec![],
            },
        ],
        resources: vec![
            resource("labour", "hour", ResourceNature::Renewable, false),
            resource("bread", "loaf", ResourceNature::Consumable, true),
        ],
        initial: vec![
            EntityGroup {
                entity_type: "household".to_string(),
                count: 10,
                values: [("need", 3), ("hours", 8), ("wanted", 0), ("unmet", 0)]
                    .map(|(name, value)| (name.to_string(), Value::Integer(value).into()))
                    .to_vec(),
                stocks: vec![],
            },
            EntityGroup {
                entity_type: "bakery".to_string(),
                count: 1,
                values: vec![],
                stocks: vec![],
            },
        ],
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![],
        },
        phases,
        seed: 1,
        rules: vec![],
    }
}

/// The village with money: the bakery pays wages, and households buy their bread.
pub fn money_village() -> Manifest {
    let mut manifest = village();
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    manifest.modules[1].parameters = vec![
        text("producer", "bakery"),
        text("labour", "labour"),
        text("good", "bread"),
        whole("labour_per_batch", 2),
        whole("good_per_batch", 1),
    ];
    manifest.modules[2] = ModuleUse {
        id: "posted_prices".to_string(),
        version: 1,
        parameters: vec![
            text("household", "household"),
            text("producer", "bakery"),
            text("labour", "labour"),
            text("good", "bread"),
            text("money", "money"),
            whole("wage", 1),
            whole("price", 2),
        ],
    };
    manifest.modules.insert(
        1,
        ModuleUse {
            id: "fixed_money".to_string(),
            version: 1,
            parameters: vec![text("property", "money")],
        },
    );
    manifest
        .absent
        .retain(|category| *category != Category::Finance);
    for (entity_type, group) in manifest.entity_types.iter_mut().zip(&mut manifest.initial) {
        entity_type.properties.push(Property {
            name: "money".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
        let start = if entity_type.name == "bakery" { 60 } else { 0 };
        group
            .values
            .push(("money".to_string(), Value::Integer(start).into()));
    }
    manifest
}
