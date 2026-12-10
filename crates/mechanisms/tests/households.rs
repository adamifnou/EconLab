//! What households want and eat: unmet need and the reserve.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{bakery, gift, household, set_parameter, transfers, uses, village_of, village_with};

#[test]
fn unmet_is_the_need_not_eaten_in_a_shortage_and_returns_to_zero_once_there_is_enough() {
    let mut manifest = village_with(&[4, 2, 2], 4);
    manifest.modules.push(uses("gift"));
    let mut modules = catalogue();
    modules.push(gift());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let unmet = |model: &Model| -> Vec<Value> {
        ids[..3]
            .iter()
            .map(|id| model.world().property(*id, "unmet").unwrap())
            .collect()
    };
    // Day 1: 4 loaves for claims of 4, 2 and 2 are shared exactly 2, 1 and 1, so each is short by half.
    model.step().unwrap();
    assert_eq!(unmet(&model), [2, 1, 1].map(Value::Integer));
    // Day 2: 10 loaves arrive for households wanting 4, 2 and 2.
    model.step().unwrap();
    assert_eq!(unmet(&model), [0, 0, 0].map(Value::Integer));
}

#[test]
fn a_reserve_is_built_then_kept_and_a_household_holding_enough_asks_for_nothing() {
    let mut manifest = village_of(vec![
        household(3, 0, 0),
        household(3, 0, 20),
        household(3, 0, 8),
        bakery(100),
    ]);
    set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(5));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h0, h1, h2, baker) = (ids[0], ids[1], ids[2], ids[3]);
    let bread = "bread".to_string();
    for day in 1..=5_i64 {
        model.step().unwrap();
        let world = model.world();
        assert_eq!(world.stock(h0, "bread"), Ok(5), "day {day}");
        assert_eq!(world.stock(h1, "bread"), Ok(20 - 3 * day), "day {day}");
        assert_eq!(world.stock(h2, "bread"), Ok(5), "day {day}");
        assert_eq!(world.property(h1, "wanted"), Ok(Value::Integer(0)));
    }
    let events = model.take_events();
    // Day 1: the first household builds its reserve; the other two already hold 8 or more.
    assert_eq!(
        transfers(&events, 1, "allocate"),
        [(baker, h0, bread.clone(), 8)]
    );
    // From day 2 on, households that held 5 want only what they ate.
    for day in 2..=5 {
        assert_eq!(
            transfers(&events, day, "allocate"),
            [(baker, h0, bread.clone(), 3), (baker, h2, bread.clone(), 3)]
        );
    }
}
