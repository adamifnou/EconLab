//! Producing in whole batches.

use econlab_kernel::Change;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{bakery, household, village_of};

#[test]
fn only_whole_batches_are_made_and_the_leftover_labour_expires() {
    // 8 hours make 4 loaves: 20 hours make 2 batches, and 4 hours are left.
    let manifest = village_of(vec![household(3, 20, 0), bakery(0)]);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    // 8 loaves are made and 3 eaten.
    assert_eq!(model.world().stock(ids[1], "bread"), Ok(5));
    assert_eq!(model.world().stock(ids[1], "labour"), Ok(0));
    let expired: Vec<_> = model
        .take_events()
        .into_iter()
        .filter(|event| event.info.tick == 1)
        .flat_map(|event| event.changes)
        .filter(|change| matches!(change, Change::Expired { .. }))
        .collect();
    assert_eq!(
        expired,
        [Change::Expired {
            entity: ids[1],
            resource: "labour".to_string(),
            amount: 4
        }]
    );
}
