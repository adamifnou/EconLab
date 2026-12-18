//! Producing from labour and a material.

use econlab_kernel::{Change, Resource, ResourceNature, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, ManifestError, Model, ModuleUse};

mod common;
use common::business::adjusting_with_business;
use common::{household, of_type, set_parameter, village_of};

fn wheat_resource() -> Resource {
    Resource {
        name: "wheat".to_string(),
        unit: "kg".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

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
    manifest.resources.push(wheat_resource());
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
    let changes: Vec<_> = model
        .take_events()
        .into_iter()
        .filter(|event| event.info.tick == 1)
        .flat_map(|event| event.changes)
        .collect();
    let produced: Vec<_> = changes
        .iter()
        .filter(|change| matches!(change, Change::Transformed { .. }))
        .collect();
    assert_eq!(
        produced,
        [&Change::Transformed {
            entity: ids[1],
            inputs: vec![("labour".to_string(), 6), ("wheat".to_string(), 4)],
            outputs: vec![("bread".to_string(), 6)],
        }]
    );
    // The 1 hour left over expires.
    let expired: Vec<_> = changes
        .iter()
        .filter(|change| matches!(change, Change::Expired { .. }))
        .collect();
    assert_eq!(
        expired,
        [&Change::Expired {
            entity: ids[1],
            resource: "labour".to_string(),
            amount: 1
        }]
    );
}

#[test]
fn business_and_an_allocation_module_run_a_month_with_materials_recipe_in_place_of_recipe() {
    const WHEAT: i64 = 1_000;
    let mut manifest = adjusting_with_business(5, 1);
    manifest.resources.push(wheat_resource());
    let bakery = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "bakery")
        .unwrap();
    bakery.stocks.push(("wheat".to_string(), WHEAT));
    let recipe = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "recipe")
        .unwrap();
    // Same labour and good per batch as `recipe`, and one wheat a batch.
    recipe.id = "materials_recipe".to_string();
    recipe
        .parameters
        .push(("material".to_string(), Value::String("wheat".to_string())));
    recipe
        .parameters
        .push(("material_per_batch".to_string(), Value::Integer(1)));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let (mut used, mut made) = (0, 0);
    for _ in 0..30 {
        model.step().unwrap();
        let events = model.take_events();
        let produced = events
            .into_iter()
            .filter(|event| event.info.kind == "produce")
            .flat_map(|event| event.changes);
        for change in produced {
            if let Change::Transformed {
                inputs, outputs, ..
            } = change
            {
                used += inputs
                    .iter()
                    .filter(|i| i.0 == "wheat")
                    .map(|i| i.1)
                    .sum::<i64>();
                made += outputs
                    .iter()
                    .filter(|o| o.0 == "bread")
                    .map(|o| o.1)
                    .sum::<i64>();
            }
        }
    }
    let world = model.world();
    let left: i64 = of_type(world, "bakery")
        .into_iter()
        .map(|id| world.stock(id, "wheat").unwrap())
        .sum();
    // The wheat that left the bakeries is the wheat the recipe recorded using, and each wheat
    // makes 1 bread (the village's good_per_batch is 1).
    assert!(used > 0, "no wheat was used");
    assert_eq!(WHEAT - left, used);
    assert_eq!(made, used);
}

/// Why `Model::start` refuses the village with `materials_recipe` after `change`.
fn refused(change: impl FnOnce(&mut Manifest)) -> String {
    let mut manifest = bakery_with_wheat(0, 1);
    change(&mut manifest);
    match Model::start(manifest, &catalogue()).err() {
        Some(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "materials_recipe", "{reason}");
            reason
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

fn not_transformable(manifest: &mut Manifest, name: &str) {
    manifest
        .resources
        .iter_mut()
        .find(|r| r.name == name)
        .unwrap()
        .transformable = false;
}

#[test]
fn equal_resources_a_non_transformable_input_and_a_missing_producer_are_refused() {
    let text = |value: &str| Value::String(value.to_string());
    for (first, second, name) in [
        ("labour", "material", "wheat"),
        ("material", "good", "bread"),
        ("labour", "good", "bread"),
    ] {
        let reason = refused(|manifest| {
            for parameter in [first, second] {
                set_parameter(manifest, "materials_recipe", parameter, text(name));
            }
        });
        for word in [first, second, name] {
            assert!(reason.contains(word), "{first}={second}: {reason}");
        }
    }
    for (resource, parameter) in [("wheat", "material"), ("labour", "labour")] {
        let reason = refused(|manifest| not_transformable(manifest, resource));
        assert!(reason.contains(resource), "{parameter}: {reason}");
        assert!(reason.contains("transformable"), "{parameter}: {reason}");
    }
    let reason = refused(|manifest| {
        set_parameter(manifest, "materials_recipe", "producer", text("nowhere"));
    });
    assert!(reason.contains("nowhere"), "{reason}");
}
