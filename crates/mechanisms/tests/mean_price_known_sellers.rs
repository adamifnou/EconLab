//! `mean_price` with `link`: the mean is taken over the sellers an agent knows (ticket 71).

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::expectations::whole_of;
use common::mean_price::manifest_with_prices;
use common::without_property;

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

/// Household 0 knows the first `known.len()` bakeries; `unknown` is the price of one more bakery
/// nobody knows. Household 1 knows no one.
fn knowing(known: &[i64], unknown: i64) -> Manifest {
    let mut prices = known.to_vec();
    prices.push(unknown);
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
    manifest
}

#[test]
fn with_a_link_each_agent_averages_only_the_sellers_it_knows() {
    // The unknown bakery is at 100: full information would give 21 for the first case.
    for (known, mean) in [
        (&[10, 10, 10, 10, 10, 10, 11][..], 10),
        (&[10, 10, 10, 11, 11, 11][..], 10),
        (&[11, 11, 11, 12, 12, 12][..], 12),
    ] {
        let mut model = Model::start(knowing(known, 100), &catalogue()).unwrap();
        let agent = model.world().entity_ids().next().unwrap();
        assert_eq!(model.step_days(1).1, None);
        assert_eq!(whole_of(&model, agent, "mean"), mean, "{known:?}");
    }
}

#[test]
fn an_agent_with_no_known_sellers_keeps_its_mean() {
    let mut manifest = knowing(&[10, 12], 100);
    for group in &mut manifest.initial[..2] {
        group
            .values
            .push(("mean".to_string(), Value::Integer(7).into()));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().take(2).collect();
    assert_eq!(model.step_days(3).1, None);
    assert_eq!(whole_of(&model, ids[0], "mean"), 11);
    assert_eq!(whole_of(&model, ids[1], "mean"), 7);
}

#[test]
fn changing_an_unknown_sellers_price_changes_nothing() {
    let means = |unknown| {
        let mut model = Model::start(knowing(&[10, 12], unknown), &catalogue()).unwrap();
        assert_eq!(model.step_days(3).1, None);
        let ids: Vec<_> = model.world().entity_ids().take(2).collect();
        ids.into_iter()
            .map(|id| whole_of(&model, id, "mean"))
            .collect::<Vec<_>>()
    };
    assert_eq!(means(100), means(1));
}

#[test]
fn two_runs_of_the_same_manifest_end_in_the_same_state_and_events() {
    let run = || {
        let mut model = Model::start(knowing(&[9, 10, 12, 15], 100), &catalogue()).unwrap();
        assert_eq!(model.step_days(10).1, None);
        (
            common::observe(&model),
            format!("{:?}", model.take_events()),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn it_refuses_a_link_type_that_is_missing_or_lacks_a_buyer_or_seller() {
    let refused = |case: &str, change: &dyn Fn(&mut Manifest)| {
        let mut manifest = knowing(&[10], 100);
        change(&mut manifest);
        match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "mean_price", "{case}: {reason}");
            }
            other => panic!("{case}: expected an install refusal, got {:?}", other.err()),
        }
    };
    refused("type missing", &|m| {
        common::set_parameter(m, "mean_price", "link", Value::String("nowhere".into()));
    });
    for property in ["buyer", "seller"] {
        refused(property, &|m| {
            without_property(m, "link", property);
            for group in &mut m.initial {
                group.values.retain(|(known, _)| known != property);
            }
        });
    }
}

/// A module "close" that puts `entity` in `status` on day 1.
fn retire(
    setup: &mut econlab_model::Setup<'_>,
    entity: u64,
    status: econlab_kernel::Status,
) -> common::Installed {
    setup.add_process(common::daily("close", "demographics", move |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("close", None, &[], &[])?;
            tx.set_status(common::population::id(entity), status)?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// Household 0 after 3 days of `manifest`, when `retire` ran `install`.
fn mean_after_closing(
    mut manifest: Manifest,
    install: fn(&mut econlab_model::Setup<'_>) -> common::Installed,
) -> i64 {
    manifest.modules.push(common::uses("close"));
    let mut modules = catalogue();
    modules.push(common::module("close", vec![], vec![], vec![], install));
    let mut model = Model::start(manifest, &modules).unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(3).1, None);
    whole_of(&model, agent, "mean")
}

// Bakeries 2, 3, 4 at 10, 12, 40 are known through links 6, 7, 8; bakery 5 (100) is unknown.
// Counting the 40 would give 62 / 3 = 21 instead of 11.

#[test]
fn a_link_to_an_inactive_seller_is_not_counted() {
    let mean = mean_after_closing(knowing(&[10, 12, 40], 100), |setup| {
        retire(setup, 4, econlab_kernel::Status::Inactive)
    });
    assert_eq!(mean, 11);
}

#[test]
fn a_link_that_is_not_living_is_not_counted() {
    let mean = mean_after_closing(knowing(&[10, 12, 40], 100), |setup| {
        retire(setup, 8, econlab_kernel::Status::Ended)
    });
    assert_eq!(mean, 11);
}

#[test]
fn a_seller_known_through_two_links_is_counted_once() {
    // Bakeries at 10 and 16 give 13; counting the 10 twice would give 36 / 3 = 12.
    let mut manifest = knowing(&[10, 16], 100);
    let duplicate = manifest.initial[manifest.initial.len() - 2].clone();
    manifest.initial.push(duplicate);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(whole_of(&model, agent, "mean"), 13);
}
