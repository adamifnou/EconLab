//! `mean_price`: each agent's `mean` is the average of the sellers' prices.

use econlab_mechanisms::catalogue;
use econlab_kernel::Value;
use econlab_model::Model;

mod common;
use common::expectations::whole_of;
use common::mean_price::manifest_with_prices;

#[test]
fn with_full_information_every_agent_averages_the_price_of_all_sellers() {
    let mut model = Model::start(
        manifest_with_prices(&[10, 10, 10, 10, 10, 10, 11]),
        &catalogue(),
    )
    .unwrap();
    let agents: Vec<_> = model.world().entity_ids().take(2).collect();
    assert_eq!(model.step_days(1).1, None);
    for agent in agents {
        assert_eq!(whole_of(&model, agent, "mean"), 10);
    }
}

#[test]
fn a_mean_exactly_between_two_whole_prices_rounds_to_the_even_one() {
    // 63 / 6 = 10.5 and 69 / 6 = 11.5.
    for (prices, mean) in [
        ([10, 10, 10, 11, 11, 11], 10),
        ([11, 11, 11, 12, 12, 12], 12),
    ] {
        let mut model = Model::start(manifest_with_prices(&prices), &catalogue()).unwrap();
        let agent = model.world().entity_ids().next().unwrap();
        assert_eq!(model.step_days(1).1, None);
        assert_eq!(whole_of(&model, agent, "mean"), mean, "{prices:?}");
    }
}

#[test]
fn with_no_active_sellers_every_agent_keeps_its_mean() {
    let mut manifest = manifest_with_prices(&[]);
    for group in &mut manifest.initial {
        group
            .values
            .push(("mean".to_string(), Value::Integer(7).into()));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let agents: Vec<_> = model.world().entity_ids().take(2).collect();
    assert_eq!(model.step_days(5).1, None);
    for agent in agents {
        assert_eq!(whole_of(&model, agent, "mean"), 7);
    }
}
