//! The village: ten households and a bakery, a year without money.

use econlab_kernel::EntityId;
use econlab_mechanisms::{catalogue, village};
use econlab_model::Model;

mod common;

#[test]
fn the_village_runs_a_year_and_matches_the_expected_table_after_every_day() {
    let mut model = Model::start(village(), &catalogue()).unwrap();

    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    let (households, others): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|id| model.world().property(*id, "need").is_ok());
    assert_eq!((households.len(), others.len()), (10, 1));
    let bakery = others[0];

    for day in 1..=365_i64 {
        assert_eq!(model.step(), Ok(day as u64));
        common::assert_village_day(model.world(), bakery, &households, day);
    }
}

#[test]
fn a_normal_day_records_work_assign_produce_allocate_and_consume_in_that_order() {
    let mut model = Model::start(village(), &catalogue()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
    }
    let events = model.take_events();
    for day in [2, 3] {
        assert_eq!(
            common::kinds(&events, day),
            ["work", "assign", "produce", "allocate", "consume"]
        );
    }
}
