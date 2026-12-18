//! Producers turn labour and a material into a good, in whole batches.

use econlab_model::{Category, Module};

use crate::{
    OVERFLOW, active, check, commit, daily, interface, text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "materials_recipe".to_string(),
        version: 1,
        categories: vec![Category::Production],
        provides: vec![interface("production", 1)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("material"),
            text_parameter("good"),
            whole_parameter("labour_per_batch", 1, None),
            whole_parameter("material_per_batch", 1, None),
            whole_parameter("good_per_batch", 1, None),
        ],
        install: |setup| {
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let material = text(setup, "material")?;
            let good = text(setup, "good")?;
            let labour_per_batch = whole(setup, "labour_per_batch")?;
            let material_per_batch = whole(setup, "material_per_batch")?;
            let good_per_batch = whole(setup, "good_per_batch")?;
            let world = setup.world();
            check::entity_type(world, &producer, &[], &[])?;
            check::transformable(world, &labour)?;
            check::transformable(world, &material)?;
            check::resource(world, &good)?;
            check::different("resource", ("labour", &labour), ("material", &material))?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            check::different("resource", ("material", &material), ("good", &good))?;
            setup.add_process(daily("produce", "production", move |tick| {
                let mut tx = tick.begin("produce", None, &[], &[])?;
                for id in active(&tx, &producer) {
                    let batches = (tx.stock(id, &labour)? / labour_per_batch)
                        .min(tx.stock(id, &material)? / material_per_batch);
                    if batches > 0 {
                        let labour_used = batches.checked_mul(labour_per_batch).ok_or(OVERFLOW)?;
                        let material_used =
                            batches.checked_mul(material_per_batch).ok_or(OVERFLOW)?;
                        let made = batches.checked_mul(good_per_batch).ok_or(OVERFLOW)?;
                        tx.transform(
                            id,
                            &[(&labour, labour_used), (&material, material_used)],
                            &[(&good, made)],
                        )?;
                    }
                }
                commit(tx)
            }));
            Ok(())
        },
    }
}
