//! `mean_price`: each agent's `mean` is the average of the sellers' prices.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Manifest, Model, ModuleUse};

mod common;
use common::expectations::{whole, whole_of};
use common::{bakery, household, set_parameter, village_of};

/// Two households and one bakery per price, running `mean_price` over all of them.
fn manifest_with_prices(prices: &[i64]) -> Manifest {
    let mut groups = vec![household(3, 0, 0), household(3, 0, 0)];
    for price in prices {
        let mut seller = bakery(0);
        seller
            .values
            .push(("price".to_string(), Value::Integer(*price).into()));
        groups.push(seller);
    }
    let mut manifest = village_of(groups);
    for (entity, property) in [("household", "mean"), ("bakery", "price")] {
        manifest
            .entity_types
            .iter_mut()
            .find(|e| e.name == entity)
            .unwrap()
            .properties
            .push(whole(property, None));
    }
    manifest
        .absent
        .retain(|category| *category != Category::Information);
    manifest.modules.push(ModuleUse {
        id: "mean_price".to_string(),
        version: 1,
        parameters: vec![],
    });
    for (name, value) in [
        ("agent", "household"),
        ("seller", "bakery"),
        ("price", "price"),
        ("mean", "mean"),
    ] {
        set_parameter(
            &mut manifest,
            "mean_price",
            name,
            Value::String(value.to_string()),
        );
    }
    manifest
}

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
