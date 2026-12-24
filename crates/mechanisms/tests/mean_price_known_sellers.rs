//! `mean_price` with `link`: the mean is taken over the sellers an agent knows (ticket 71).

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Model};

mod common;
use common::expectations::whole_of;
use common::mean_price::manifest_with_prices;

fn reference(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

#[test]
fn with_a_link_each_agent_averages_only_the_sellers_it_knows() {
    // Household 0 knows the first `known` bakeries; the last one, at 100, is unknown to it.
    // Full information would give 23 for the first case.
    for (known, mean) in [
        (&[10, 10, 10, 10, 10, 10, 11][..], 10),
        (&[10, 10, 10, 11, 11, 11][..], 10),
        (&[11, 11, 11, 12, 12, 12][..], 12),
    ] {
        let mut prices = known.to_vec();
        prices.push(100);
        let mut manifest = manifest_with_prices(&prices);
        manifest.entity_types.push(EntityType {
            name: "link".to_string(),
            version: 1,
            properties: vec![reference("buyer"), reference("seller")],
        });
        for seller in 0..known.len() as u64 {
            manifest.initial.push(EntityGroup {
                entity_type: "link".to_string(),
                count: 1,
                values: vec![
                    (
                        "buyer".to_string(),
                        Value::Reference(common::population::id(0)).into(),
                    ),
                    (
                        "seller".to_string(),
                        // Households are entities 0 and 1; the bakeries follow.
                        Value::Reference(common::population::id(2 + seller)).into(),
                    ),
                ],
                stocks: vec![],
            });
        }
        common::set_parameter(
            &mut manifest,
            "mean_price",
            "link",
            Value::String("link".to_string()),
        );
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let agent = model.world().entity_ids().next().unwrap();
        assert_eq!(model.step_days(1).1, None);
        assert_eq!(whole_of(&model, agent, "mean"), mean, "{known:?}");
    }
}
