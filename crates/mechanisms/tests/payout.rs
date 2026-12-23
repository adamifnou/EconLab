//! The module `payout`: firms keep a buffer of their wage bill and pay the rest to households.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::{Worker, employment_manifest};
use common::population::id;
use common::{number, uses};

#[test]
fn a_firm_keeps_its_buffer_and_pays_the_rest_to_households_in_proportion_to_their_money() {
    // Firm 0: wage 60, two workers (1 and 2). It starts with 320, pays 120 in wages and holds 200.
    // The workers start with 40 and 240, so hold 100 and 300 after wages.
    let workers = [1, 2].map(|_| Worker {
        hours: 8,
        employer: Some(0),
    });
    let mut manifest = employment_manifest(60, 320, &workers);
    for (group, money) in [(1, 40), (2, 240)] {
        manifest.initial[group]
            .values
            .push(("money".to_string(), Value::Integer(money).into()));
    }
    let mut payout = uses("payout");
    payout.parameters = vec![
        ("holder".to_string(), Value::String("worker".to_string())),
        ("firm".to_string(), Value::String("firm".to_string())),
        ("money".to_string(), Value::String("money".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("buffer_ppm".to_string(), Value::Integer(100_000)),
    ];
    manifest.modules.push(payout);

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..21 {
        model.step().unwrap();
    }
    // Buffer 10% of 120 = 12; payout 188, shared 100:300 = 47 and 141.
    let money = |entity| number(model.world(), id(entity), "money");
    assert_eq!([money(0), money(1), money(2)], [12, 100 + 47, 300 + 141]);
}
