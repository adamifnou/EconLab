//! `planned_spending`: each household plans to buy the goods that its money buys at the mean
//! price, scaled by `z^alpha` (Lengnick 2013, eq. 12).

use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::expectations::whole_of;
use common::planned_spending::manifest_with;

#[test]
fn a_household_with_a_hundred_goods_of_money_plans_to_buy_a_hundred_to_the_alpha() {
    // z = 10^11 / (1000 * 10^6) = 100 goods; 100^0.9 = 63.0957 goods = 63,095.7 milli-goods.
    let mut model = Model::start(
        manifest_with(100_000_000_000, 1_000_000, (9, 10)),
        &catalogue(),
    )
    .unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(1).1, None);
    let plan = whole_of(&model, agent, "plan") as f64;
    let expected = 100f64.powf(0.9) * 1000.0 * 65536.0;
    assert!(
        (plan - expected).abs() <= expected * 1e-9 + 1.0,
        "plan {plan} expected {expected}"
    );
}
