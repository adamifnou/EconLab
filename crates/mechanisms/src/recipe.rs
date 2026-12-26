//! Producers turn labour into a good, in whole batches.

use econlab_model::{Category, Description, Module};

use crate::{
    OVERFLOW, active, check, commit, daily, interface, text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "recipe".to_string(),
        version: 1,
        categories: vec![Category::Production],
        provides: vec![interface("production", 1)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            whole_parameter("labour_per_batch", 1, None),
            whole_parameter("good_per_batch", 1, None),
        ],
        description: Description {
            inputs: "Each producer's stock of labour, and the labour and good per batch.".to_string(),
            outputs: "Whole batches of the good made, and the labour they used removed from the producer.".to_string(),
            constraints: "Only whole batches are made, and the labour used and good made are fixed ratios, so production has constant returns in whole batches.".to_string(),
            information: "Only the producer's own labour stock.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if the producer type or a resource is missing, labour cannot be transformed, or labour and good are the same resource. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day a producer turns as many whole batches of labour into the good as its labour allows, using a fixed amount of labour for a fixed amount of good per batch; leftover labour stays unused.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            ..Default::default()
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["produce"]);
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let labour_per_batch = whole(setup, "labour_per_batch")?;
            let good_per_batch = whole(setup, "good_per_batch")?;
            let world = setup.world();
            check::entity_type(world, &producer, &[], &[])?;
            check::transformable(world, &labour)?;
            check::resource(world, &good)?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            setup.add_process(daily("produce", "production", move |tick| {
                let mut tx = tick.begin("produce", None, &[], &[])?;
                for id in active(&tx, &producer) {
                    let batches = tx.stock(id, &labour)? / labour_per_batch;
                    if batches > 0 {
                        let used = batches.checked_mul(labour_per_batch).ok_or(OVERFLOW)?;
                        let made = batches.checked_mul(good_per_batch).ok_or(OVERFLOW)?;
                        tx.transform(id, &[(&labour, used)], &[(&good, made)])?;
                    }
                }
                commit(tx)
            }));
            Ok(())
        },
    }
}
