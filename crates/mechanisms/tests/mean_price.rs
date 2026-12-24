//! `mean_price`: each agent's `mean` is the average of the sellers' prices.

use econlab_mechanisms::catalogue;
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
