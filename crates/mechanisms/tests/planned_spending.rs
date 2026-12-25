//! `planned_spending`: each household plans to buy the goods that its money buys at the mean
//! price, scaled by `z^alpha` (Lengnick 2013, eq. 12).

use econlab_kernel::{Period, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Model, ModuleUse};

mod common;
use common::expectations::{whole, whole_of};
use common::{household, set_parameter, village_of};

/// One household with money `m` and mean price `p`, running `planned_spending` at the start of a
/// 7-tick week; the village's own modules (so no `subsistence`) are left out.
fn manifest_with(m: i64, p: i64, alpha: (i64, i64)) -> econlab_model::Manifest {
    let mut agent = household(0, 0, 0);
    for (name, value) in [("money", m), ("price", p)] {
        agent
            .values
            .push((name.to_string(), Value::Integer(value).into()));
    }
    let mut manifest = village_of(vec![agent]);
    manifest.modules.clear();
    manifest.calendar.periods.push(Period {
        name: "week".to_string(),
        ticks: 7,
    });
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .extend(["money", "price", "plan", "unpriced"].map(|name| whole(name, None)));
    manifest
        .absent
        .retain(|category| *category != Category::Information);
    manifest.modules.push(ModuleUse {
        id: "planned_spending".to_string(),
        version: 1,
        parameters: vec![],
    });
    for (name, value) in [
        ("agent", Value::String("household".to_string())),
        ("money", Value::String("money".to_string())),
        ("price", Value::String("price".to_string())),
        ("plan", Value::String("plan".to_string())),
        ("unpriced", Value::String("unpriced".to_string())),
        ("every", Value::String("week".to_string())),
        ("at", Value::String("start".to_string())),
        ("alpha_num", Value::Integer(alpha.0)),
        ("alpha_den", Value::Integer(alpha.1)),
        ("price_unit", Value::Integer(1000)),
        ("plan_unit", Value::Integer(1000)),
    ] {
        set_parameter(&mut manifest, "planned_spending", name, value);
    }
    manifest
}

#[test]
fn a_household_with_a_hundred_goods_of_money_plans_to_buy_a_hundred_to_the_alpha() {
    // z = 10^11 / (1000 * 10^6) = 100 goods; 100^0.9 = 63.0957 goods = 63,095.7 milli-goods.
    let mut model = Model::start(manifest_with(100_000_000_000, 1_000_000, (9, 10)), &catalogue())
        .unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(1).1, None);
    let plan = whole_of(&model, agent, "plan") as f64;
    let expected = 63_095.7344_f64 * 65536.0;
    assert!(
        (plan - expected).abs() <= expected * 1e-9 + 1.0,
        "plan {plan} expected {expected}"
    );
}
