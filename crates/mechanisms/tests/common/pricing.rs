//! Worlds for the `inventory_pricing` tests: firms holding bread, each with its own price and
//! expected demand, over a 21-day `month`.

use econlab_kernel::Value;
use econlab_model::{EntityGroup, Manifest};

use super::employment::employment_manifest;
use super::population::id;
use super::uses;
use super::wages::{text, whole};

/// A wage of 6,300,000 with output 63,000 a worker-period puts marginal cost at 100.
pub const WAGE: i64 = 6_300_000;
pub const OUTPUT: i64 = 63_000;
pub const DEMAND: i64 = 100;

/// One firm: its inventory of bread and its price.
#[derive(Clone)]
pub struct Firm {
    pub inventory: i64,
    pub price: i64,
}

/// These firms (entity 0 onwards), each with expected demand `DEMAND` and `vacancies` 0, running
/// `inventory_pricing` monthly with Lengnick's bands and bounds and no price step.
pub fn world(firms: &[Firm]) -> Manifest {
    world_with_workers(firms, &[])
}

/// Like `world`, with one worker (after the firms) linked to each firm number in `employers`.
pub fn world_with_workers(firms: &[Firm], employers: &[u64]) -> Manifest {
    let mut manifest = employment_manifest(WAGE, 1_000, &[]);
    manifest.modules.retain(|module| module.id != "employment");
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    for name in ["price", "demand"] {
        let mut property = kind.properties[0].clone();
        property.name = name.to_string();
        kind.properties.push(property);
    }
    manifest.initial = firms
        .iter()
        .map(|firm| EntityGroup {
            entity_type: "firm".to_string(),
            count: 1,
            values: vec![
                ("money".to_string(), Value::Integer(1_000).into()),
                ("wage".to_string(), Value::Integer(WAGE).into()),
                ("price".to_string(), Value::Integer(firm.price).into()),
                ("demand".to_string(), Value::Integer(DEMAND).into()),
            ],
            stocks: vec![("bread".to_string(), firm.inventory)],
        })
        .collect();
    for employer in employers {
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 1,
            values: vec![
                ("hours".to_string(), Value::Integer(8).into()),
                (
                    "employer".to_string(),
                    Value::Reference(id(*employer)).into(),
                ),
            ],
            stocks: vec![],
        });
    }
    let mut module = uses("inventory_pricing");
    module.parameters = vec![
        text("worker", "worker"),
        text("firm", "firm"),
        text("good", "bread"),
        text("demand", "demand"),
        text("every", "month"),
        text("at", "start"),
        whole("lower_band_ppm", 250_000),
        whole("upper_band_ppm", 1_000_000),
        whole("lower_bound_ppm", 1_025_000),
        whole("upper_bound_ppm", 1_150_000),
        whole("output", OUTPUT),
        whole("raise_ppm", 0),
        whole("cut_ppm", 0),
    ];
    manifest.modules.push(module);
    manifest
}
