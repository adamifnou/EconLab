//! The smallest complete economy: work, production, sharing and eating, without money.

use econlab_kernel::{
    Calendar, EntityType, Property, Resource, ResourceNature, Value, ValueType, engine_version,
};
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse, standard_phases};

/// The smallest complete economy: work, production, sharing and eating, without money.
pub fn village() -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let used = |id: &str, parameters: &[(&str, Value)]| ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: parameters
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
    };
    let names = [
        ("household", text("household")),
        ("producer", text("bakery")),
        ("labour", text("labour")),
        ("good", text("bread")),
    ];
    let pick = |wanted: &[&str]| -> Vec<(&str, Value)> {
        names
            .iter()
            .filter(|(name, _)| wanted.contains(name))
            .cloned()
            .collect()
    };
    let mut recipe = pick(&["producer", "labour", "good"]);
    recipe.push(("labour_per_batch", Value::Integer(8)));
    recipe.push(("good_per_batch", Value::Integer(4)));

    let count = |name: &str, mutable: bool| Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0),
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
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![
            used("subsistence", &pick(&["household", "labour", "good"])),
            used("recipe", &recipe),
            used("administrative_allocation", &names),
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
                    .map(|(name, value)| (name.to_string(), Value::Integer(value)))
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
    }
}
