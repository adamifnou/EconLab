//! Producing from labour and a material.

use econlab_kernel::{Resource, ResourceNature, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Model, ModuleUse};

mod common;
use common::{household, village_of};

#[test]
fn the_material_limits_the_batches_and_its_leftover_stays_with_the_producer() {
    // 3 labour + 2 wheat make 3 bread. 24 labour allow 8 batches, 7 wheat allow 3: 9 bread are made.
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let mut manifest = village_of(vec![
        household(0, 24, 0),
        EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![],
            stocks: vec![("wheat".to_string(), 7)],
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
    let recipe = manifest.modules.iter_mut().find(|m| m.id == "recipe").unwrap();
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
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (_, failure) = model.step_days(1);
    assert_eq!(failure, None);
    assert_eq!(model.world().stock(ids[1], "bread"), Ok(9));
    assert_eq!(model.world().stock(ids[1], "wheat"), Ok(1));
}
