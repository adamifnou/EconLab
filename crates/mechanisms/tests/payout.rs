//! The module `payout`: firms keep a buffer of their wage bill and pay the rest to households.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::{Worker, employment_manifest};
use common::population::id;
use common::{number, observe, uses};
use econlab_model::{EntityGroup, Manifest};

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

/// Firm 0 (wage 60) with workers 1 and 2, and the firms of `extra` (wage, money) each with one
/// worker, after the others. Workers start with `held` money (those of the extra firms with 0).
/// `payout` has a 10% buffer.
fn world(firm_money: i64, held: [i64; 2], extra: &[(i64, i64)], seed: u64) -> Manifest {
    let workers = [1, 2].map(|_| Worker {
        hours: 8,
        employer: Some(0),
    });
    let mut manifest = employment_manifest(60, firm_money, &workers);
    manifest.seed = seed;
    for (group, money) in [(1, held[0]), (2, held[1])] {
        manifest.initial[group]
            .values
            .push(("money".to_string(), Value::Integer(money).into()));
    }
    let worker = manifest.initial[1].clone();
    let firm = manifest.initial[0].clone();
    for (wage, money) in extra {
        let boss = manifest.initial.len() as u64;
        let mut group: EntityGroup = firm.clone();
        group.values = vec![
            ("money".to_string(), Value::Integer(*money).into()),
            ("wage".to_string(), Value::Integer(*wage).into()),
        ];
        manifest.initial.push(group);
        let mut hand = worker.clone();
        hand.values
            .retain(|(name, _)| name != "employer" && name != "money");
        hand.values
            .push(("employer".to_string(), Value::Reference(id(boss)).into()));
        manifest.initial.push(hand);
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
    manifest
}

fn month(manifest: Manifest) -> Model {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..21 {
        model.step().unwrap();
    }
    model
}

#[test]
fn only_a_firm_above_its_buffer_pays() {
    // Firm 0 holds 200 after wages (buffer 12). Firm 3 (wage 100, one worker 4) holds 5 after
    // wages, below its buffer of 10: it pays nothing.
    let model = month(world(320, [40, 240], &[(100, 105)], 0));
    let money = |entity| number(model.world(), id(entity), "money");
    assert_eq!([money(0), money(3)], [12, 5]);
    // Holders had 100, 300 and 100, and share the 188 of firm 0.
    assert_eq!(money(1) + money(2) + money(4), 500 + 188);
}

#[test]
fn nothing_is_paid_when_the_holders_have_no_money() {
    // Wage 0: nobody ever holds money, so the firm keeps its 200.
    let workers = [1, 2].map(|_| Worker {
        hours: 8,
        employer: Some(0),
    });
    let mut manifest = employment_manifest(0, 200, &workers);
    let mut payout = uses("payout");
    payout.parameters = world(0, [0, 0], &[], 0).modules.pop().unwrap().parameters;
    manifest.modules.push(payout);
    let model = month(manifest);
    let money = |entity| number(model.world(), id(entity), "money");
    assert_eq!([money(0), money(1), money(2)], [200, 0, 0]);
}

#[test]
fn the_remainder_goes_by_chance_without_favouring_anyone_and_the_total_is_exact() {
    // Workers hold 100 and 200 after wages; the pool of 188 is 62.67 and 125.33 exactly, so
    // worker 1 gets 63 with probability 2/3 (and 62 otherwise), worker 2 the rest.
    let mut rounded_up = 0;
    for seed in 0..400 {
        let model = month(world(320, [40, 140], &[], seed));
        let money = |entity| number(model.world(), id(entity), "money");
        let (first, second) = (money(1) - 100, money(2) - 200);
        assert_eq!(first + second, 188, "seed {seed}");
        assert!([62, 63].contains(&first), "seed {seed}: {first}");
        rounded_up += i64::from(first == 63);
    }
    // Binomial(400, 2/3): mean 266.7, sd 9.4; five sd either side.
    assert!((220..=314).contains(&rounded_up), "{rounded_up}");
}

#[test]
fn money_is_conserved_and_the_same_seed_gives_the_same_run() {
    let run = |seed| {
        let mut model =
            Model::start(world(320, [40, 140], &[(100, 105)], seed), &catalogue()).unwrap();
        let total = |model: &Model| common::everyones_money(model.world()).iter().sum::<i64>();
        let before = total(&model);
        for _ in 0..42 {
            model.step().unwrap();
        }
        assert_eq!(total(&model), before);
        (observe(&model), format!("{:?}", model.take_events()))
    };
    assert_eq!(run(5), run(5));
}

#[test]
fn shares_follow_the_weight_property_when_one_is_named_instead_of_money() {
    // Workers hold 100 and 300 after wages but have equity 3 and 1: the 188 splits 141 and 47.
    let mut manifest = world(320, [40, 240], &[], 0);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "worker")
        .unwrap()
        .properties
        .push(econlab_kernel::Property {
            name: "equity".to_string(),
            value_type: econlab_kernel::ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    for (group, equity) in [(1, 3), (2, 1)] {
        manifest.initial[group]
            .values
            .push(("equity".to_string(), Value::Integer(equity).into()));
    }
    manifest
        .modules
        .last_mut()
        .unwrap()
        .parameters
        .push(("weight".to_string(), Value::String("equity".to_string())));
    let model = month(manifest);
    let money = |entity| number(model.world(), id(entity), "money");
    assert_eq!([money(0), money(1), money(2)], [12, 100 + 141, 300 + 47]);
}

#[test]
fn payout_refuses_to_pay_at_the_start_of_the_period() {
    let mut manifest = world(320, [40, 240], &[], 0);
    common::set_parameter(
        &mut manifest,
        "payout",
        "at",
        Value::String("start".to_string()),
    );
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "payout");
            assert!(reason.contains("start"), "{reason}");
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn a_buffer_too_big_to_compute_stops_the_run_with_an_error() {
    // No employment: the firm's wage and employees stay as set. 3 employees at the largest
    // wage and the largest buffer make wage * employees * buffer_ppm exceed even 128 bits.
    let mut manifest = world(320, [40, 240], &[], 0);
    manifest.modules.retain(|used| used.id != "employment");
    let firm = &mut manifest.initial[0];
    firm.values.retain(|(name, _)| name != "wage");
    firm.values.extend([
        ("wage".to_string(), Value::Integer(i64::MAX).into()),
        ("employees".to_string(), Value::Integer(3).into()),
    ]);
    common::set_parameter(
        &mut manifest,
        "payout",
        "buffer_ppm",
        Value::Integer(i64::MAX),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let stopped = (0..21).map(|_| model.step()).find(Result::is_err);
    assert!(stopped.is_some(), "the run went on");
}

fn refused_by_payout(manifest: Manifest) {
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, .. }) => assert_eq!(module, "payout"),
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn payout_refuses_one_type_as_both_holder_and_firm() {
    let mut manifest = world(320, [40, 240], &[], 0);
    let same = Value::String("firm".to_string());
    common::set_parameter(&mut manifest, "payout", "holder", same);
    refused_by_payout(manifest);
}

#[test]
fn payout_refuses_a_weight_the_holder_type_lacks_or_that_is_not_a_whole_number() {
    // "nothing" is not a property of a worker; "employer" is a reference.
    for weight in ["nothing", "employer"] {
        let mut manifest = world(320, [40, 240], &[], 0);
        let named = Value::String(weight.to_string());
        common::set_parameter(&mut manifest, "payout", "weight", named);
        refused_by_payout(manifest);
    }
}

fn install_closing(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("close", "demographics", |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("close", None, &[], &[])?;
            tx.set_status(id(2), econlab_kernel::Status::Inactive)?;
            tx.set_status(id(3), econlab_kernel::Status::Inactive)?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn an_inactive_firm_pays_nothing_and_an_inactive_holder_gets_nothing_and_is_not_counted() {
    // No employment. Firm 0 holds 200 (no buffer: no employees); firm 3 holds 500 but is
    // inactive. Holders 1 (100) and 4 (0) are active; holder 2 (300) is inactive.
    let mut manifest = world(200, [100, 300], &[(100, 500)], 0);
    manifest.modules.retain(|used| used.id != "employment");
    manifest.modules.push(uses("close"));
    let mut modules = catalogue();
    modules.push(common::module(
        "close",
        vec![],
        vec![],
        vec![],
        install_closing,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 0..21 {
        model.step().unwrap();
    }
    let money = |entity| number(model.world(), id(entity), "money");
    assert_eq!(
        [money(0), money(1), money(2), money(3), money(4)],
        [0, 300, 300, 500, 0]
    );
}
