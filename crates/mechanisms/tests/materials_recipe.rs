//! Producing from labour and a material.

use econlab_kernel::{Change, Resource, ResourceNature, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, Model, ModuleUse};

mod common;
use common::{household, village_of};

/// The village where 3 labour + 2 wheat make 3 bread, with a household offering `hours` and a
/// bakery holding `wheat`. Entities: the household, then the bakery.
fn bakery_with_wheat(hours: i64, wheat: i64) -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let mut manifest = village_of(vec![
        household(0, hours, 0),
        EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![],
            stocks: vec![("wheat".to_string(), wheat)],
        },
    ]);
    manifest.resources.push(Resource {
        name: "wheat".to_string(),
        unit: "kg".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    let recipe = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "recipe")
        .unwrap();
    *recipe = ModuleUse {
        id: "materials_recipe".to_string(),
        version: 1,
        parameters: vec![
            text("producer", "bakery"),
            text("labour", "labour"),
            text("material", "wheat"),
            text("good", "bread"),
            whole("labour_per_batch", 3),
            whole("material_per_batch", 2),
            whole("good_per_batch", 3),
        ],
    };
    manifest
}

#[test]
fn the_material_limits_the_batches_and_its_leftover_stays_with_the_producer() {
    // 24 labour allow 8 batches, 7 wheat allow 3: 9 bread are made.
    let mut model = Model::start(bakery_with_wheat(24, 7), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (_, failure) = model.step_days(1);
    assert_eq!(failure, None);
    assert_eq!(model.world().stock(ids[1], "bread"), Ok(9));
    assert_eq!(model.world().stock(ids[1], "wheat"), Ok(1));
}

#[test]
fn the_labour_limits_the_batches_and_the_unused_material_stays_and_inputs_match_the_record() {
    // 7 labour allow 2 batches, 20 wheat allow 10: 6 bread are made from 6 labour and 4 wheat.
    let mut model = Model::start(bakery_with_wheat(7, 20), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    assert_eq!(model.world().stock(ids[1], "bread"), Ok(6));
    assert_eq!(model.world().stock(ids[1], "wheat"), Ok(16));
    let produced: Vec<_> = model
        .take_events()
        .into_iter()
        .filter(|event| event.info.kind == "produce")
        .flat_map(|event| event.changes)
        .collect();
    assert_eq!(
        produced,
        [Change::Transformed {
            entity: ids[1],
            inputs: vec![("labour".to_string(), 6), ("wheat".to_string(), 4)],
            outputs: vec![("bread".to_string(), 6)],
        }]
    );
}
