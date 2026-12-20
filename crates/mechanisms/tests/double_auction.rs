//! The module `double_auction`: zero-intelligence traders in one period per tick.

use econlab_kernel::{Event, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::double_auction::{buyers, manifest, sellers};
use common::of_type;

fn number(model: &Model, id: econlab_kernel::EntityId, name: &str) -> i64 {
    match model.world().property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_2x2_unconstrained_market_with_both_bounds_at_100_matches_the_hand_table() {
    // Buyers' values 150 and 120, sellers' costs 50 and 80; every trade is at 100.
    let groups = [
        buyers(1, "150", 1000),
        buyers(1, "120", 1000),
        sellers(1, "50", 0),
        sellers(1, "80", 0),
    ];
    let mut model = Model::start(
        manifest(&groups, "zi_unconstrained", 100, 100),
        &catalogue(),
    )
    .expect("double_auction starts");
    let buyer_ids = of_type(model.world(), "buyer");
    let seller_ids = of_type(model.world(), "seller");

    model.step().expect("one period runs");
    let events: Vec<Event> = model.take_events();

    let trades = events.iter().filter(|e| e.info.kind == "trade").count();
    assert_eq!(trades, 2);
    // Surplus: value - 100 for buyers, 100 - cost for sellers.
    let surplus = |ids: &[econlab_kernel::EntityId]| -> Vec<i64> {
        ids.iter()
            .map(|id| number(&model, *id, "surplus"))
            .collect()
    };
    assert_eq!(surplus(&buyer_ids), [50, 20]);
    assert_eq!(surplus(&seller_ids), [50, 20]);
    for id in &buyer_ids {
        assert_eq!(number(&model, *id, "money"), 900);
    }
    for id in &seller_ids {
        assert_eq!(number(&model, *id, "money"), 100);
    }
    for id in buyer_ids.iter().chain(&seller_ids) {
        assert_eq!(model.world().stock(*id, "units"), Ok(0));
    }
}
