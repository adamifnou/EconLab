//! `mean_price`: each agent's `mean` is the average of the sellers' prices.

use econlab_kernel::Value;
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

/// Two agents at mean 7 and two sellers at 10, updating every 7 days at `at`: the first agent's
/// mean after each of the first 8 days.
fn weekly_means(at: &str) -> Vec<i64> {
    let mut manifest = manifest_with_prices(&[10, 10]);
    manifest.calendar.periods.push(econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 7,
    });
    for group in &mut manifest.initial[..2] {
        group
            .values
            .push(("mean".to_string(), Value::Integer(7).into()));
    }
    for (name, value) in [("every", "week"), ("at", at)] {
        common::set_parameter(
            &mut manifest,
            "mean_price",
            name,
            Value::String(value.to_string()),
        );
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let agent = model.world().entity_ids().next().unwrap();
    (0..8)
        .map(|_| {
            assert_eq!(model.step_days(1).1, None);
            whole_of(&model, agent, "mean")
        })
        .collect()
}

#[test]
fn the_mean_updates_only_on_its_period_at_the_start_or_the_end_of_it() {
    assert_eq!(weekly_means("end"), [7, 7, 7, 7, 7, 7, 10, 10]);
    assert_eq!(weekly_means("start"), [10; 8]);
}

#[test]
fn two_runs_of_the_same_manifest_end_in_the_same_state_and_events() {
    let run = || {
        let mut model = Model::start(manifest_with_prices(&[9, 10, 12, 15]), &catalogue()).unwrap();
        assert_eq!(model.step_days(10).1, None);
        (
            common::observe(&model),
            format!("{:?}", model.take_events()),
        )
    };
    assert_eq!(run(), run());
}

fn install_closing(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("close", "demographics", |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("close", None, &[], &[])?;
            // Household 1 and the dear bakery (the fourth).
            for entity in [1, 5] {
                tx.set_status(
                    common::population::id(entity),
                    econlab_kernel::Status::Inactive,
                )?;
            }
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn an_inactive_seller_is_not_averaged_and_an_inactive_agent_keeps_its_mean() {
    // Active sellers 10, 10, 10 give 10; with the inactive seller at 30 the mean would be 15.
    let mut manifest = manifest_with_prices(&[10, 10, 10, 30]);
    manifest.modules.push(common::uses("close"));
    for group in &mut manifest.initial[..2] {
        group
            .values
            .push(("mean".to_string(), Value::Integer(7).into()));
    }
    let mut modules = catalogue();
    modules.push(common::module(
        "close",
        vec![],
        vec![],
        vec![],
        install_closing,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().take(2).collect();
    assert_eq!(model.step_days(3).1, None);
    assert_eq!(whole_of(&model, ids[0], "mean"), 10);
    assert_eq!(whole_of(&model, ids[1], "mean"), 7);
}
