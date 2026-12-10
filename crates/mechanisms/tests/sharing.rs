//! Sharing the good out when there is not enough.

use econlab_kernel::Change;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::village_with;

#[test]
fn seven_loaves_for_households_wanting_five_three_and_two_are_shared_four_two_and_one() {
    let mut model = Model::start(village_with(&[5, 3, 2], 7), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let bakery = ids[3];
    model.step().unwrap();

    let events = model.take_events();
    let allocations: Vec<_> = events
        .iter()
        .filter(|event| event.info.kind == "allocate")
        .collect();
    assert_eq!(allocations.len(), 1);
    let received: Vec<i64> = ids[..3]
        .iter()
        .map(|household| {
            allocations[0]
                .changes
                .iter()
                .filter_map(|change| match change {
                    Change::Transferred {
                        from,
                        to,
                        resource,
                        amount,
                    } if to == household && *from == bakery && resource == "bread" => {
                        Some(*amount)
                    }
                    _ => None,
                })
                .sum()
        })
        .collect();
    assert_eq!(received, [4, 2, 1]);
}
