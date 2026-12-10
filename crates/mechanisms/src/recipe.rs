//! Producers turn labour into a good, in whole batches.

use econlab_model::{Category, Module};

use crate::{
    OVERFLOW, active, check, commit, daily, interface, text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "recipe".to_string(),
        version: 1,
        categories: vec![Category::Production],
        provides: vec![interface("production")],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            whole_parameter("labour_per_batch", 1, None),
            whole_parameter("good_per_batch", 1, None),
        ],
        install: |setup| {
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let labour_per_batch = whole(setup, "labour_per_batch")?;
            let good_per_batch = whole(setup, "good_per_batch")?;
            let world = setup.world();
            check::entity_type(world, &producer, &[], &[])?;
            check::transformable(world, &labour)?;
            check::transformable(world, &good)?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            setup.add_process(daily("produce", "production", move |tick| {
                let mut plan = vec![];
                for id in active(tick, &producer) {
                    let batches = tick.stock(id, &labour)? / labour_per_batch;
                    if batches > 0 {
                        let used = batches.checked_mul(labour_per_batch).ok_or(OVERFLOW)?;
                        let made = batches.checked_mul(good_per_batch).ok_or(OVERFLOW)?;
                        plan.push((id, used, made));
                    }
                }
                let mut tx = tick.begin("produce", None, &[], &[])?;
                for (id, used, made) in plan {
                    tx.transform(id, &[(&labour, used)], &[(&good, made)])?;
                }
                commit(tx)
            }));
            Ok(())
        },
    }
}
