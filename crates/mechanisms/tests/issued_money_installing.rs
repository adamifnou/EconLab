//! `issued_money` refuses to install, saying why, when what it needs is missing or wrong.

use econlab_kernel::{EntityId, ScheduleError, Status, TransactionInfo, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model, Module};

mod common;
use common::{
    Installed, change_property, holder_type, holders, module, policy, uses, without_property,
    world_of,
};

/// A bank, then two households holding 5 each, running `issued_money` that issues nothing.
fn base() -> Manifest {
    world_of(
        vec![holders("household", 2, 5)],
        policy("household", 0, "day"),
    )
}

fn start(manifest: Manifest, extra: Vec<Module>) -> Result<Model, ManifestError> {
    let mut modules = catalogue();
    modules.extend(extra);
    Model::start(manifest, &modules)
}

/// Asserts that `issued_money` refuses `case`, naming every word of `mentions`.
fn assert_refused(case: &str, change: impl FnOnce(&mut Manifest), mentions: &[&str]) {
    let mut manifest = base();
    change(&mut manifest);
    match start(manifest, vec![]).err() {
        Some(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "issued_money", "{case}: {reason}");
            for word in mentions {
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
        }
        other => panic!("{case}: expected an install refusal, got {other:?}"),
    }
}

fn set_text(manifest: &mut Manifest, name: &str, value: &str) {
    common::set_parameter(
        manifest,
        "issued_money",
        name,
        Value::String(value.to_string()),
    );
}

/// Takes a property out of the bank's type and out of the bank's starting values.
fn strip(manifest: &mut Manifest, name: &str) {
    without_property(manifest, "bank", name);
    manifest.initial[0]
        .values
        .retain(|(known, _)| known != name);
}

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

type Case = (&'static str, fn(&mut Manifest, &str), Vec<&'static str>);

fn start_at(manifest: &mut Manifest, name: &str, value: i64) {
    for (known, held) in &mut manifest.initial[0].values {
        if known == name {
            *held = Value::Integer(value).into();
        }
    }
}

#[test]
fn issued_and_destroyed_must_be_required_mutable_uncapped_whole_numbers_starting_at_0() {
    let cases: Vec<Case> = vec![
        ("missing", |manifest, name| strip(manifest, name), vec![]),
        (
            "optional",
            |manifest, name| change_property(manifest, "bank", name, |p| p.optional = true),
            vec!["optional"],
        ),
        (
            "immutable",
            |manifest, name| change_property(manifest, "bank", name, |p| p.mutable = false),
            vec!["immutable"],
        ),
        (
            "not a whole number",
            |manifest, name| {
                change_property(manifest, "bank", name, |p| {
                    p.value_type = ValueType::String;
                    p.default = Value::String(String::new()).into();
                });
                manifest.initial[0]
                    .values
                    .retain(|(known, _)| known != name);
            },
            vec!["whole number"],
        ),
        (
            "no minimum",
            |manifest, name| {
                change_property(manifest, "bank", name, |p| p.value_type = whole(None, None));
            },
            vec!["no minimum"],
        ),
        (
            "minimum below 0",
            |manifest, name| {
                change_property(manifest, "bank", name, |p| {
                    p.value_type = whole(Some(-1), None);
                });
            },
            vec!["below 0"],
        ),
        (
            "a maximum",
            |manifest, name| {
                change_property(manifest, "bank", name, |p| {
                    p.value_type = whole(Some(0), Some(1000));
                });
            },
            vec!["maximum"],
        ),
        (
            "starts at 5",
            |manifest, name| start_at(manifest, name, 5),
            vec!["start", "0"],
        ),
        (
            "starts at 5 with a minimum of 5",
            |manifest, name| {
                change_property(manifest, "bank", name, |p| {
                    p.value_type = whole(Some(5), None);
                    p.default = Value::Integer(5).into();
                });
                start_at(manifest, name, 5);
            },
            vec!["start", "0"],
        ),
    ];
    for name in ["issued", "destroyed"] {
        for (case, change, mentions) in &cases {
            let mut words = vec!["bank", name];
            words.extend(mentions);
            assert_refused(
                &format!("{name} {case}"),
                |manifest| change(manifest, name),
                &words,
            );
        }
    }
}

#[test]
fn issued_money_refuses_the_wrong_number_of_active_banks() {
    assert_refused("no bank", |m| m.initial[0].count = 0, &["bank"]);
    assert_refused("two banks", |m| m.initial[0].count = 2, &["bank"]);
}

fn bank_ids(setup: &mut econlab_model::Setup<'_>) -> Vec<EntityId> {
    let world = setup.world();
    world
        .entity_ids()
        .filter(|id| world.property(*id, "issued").is_ok())
        .collect()
}

fn set_status(setup: &mut econlab_model::Setup<'_>, which: &[usize], status: Status) -> Installed {
    let banks = bank_ids(setup);
    let mut tx = setup.world().begin(TransactionInfo {
        kind: "probe".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    for index in which {
        tx.set_status(banks[*index], status)?;
    }
    tx.commit()?;
    Ok(())
}

fn probe(install: fn(&mut econlab_model::Setup<'_>) -> Installed) -> Module {
    module("probe", vec![], vec![], vec![], install)
}

type InstallFn = fn(&mut econlab_model::Setup<'_>) -> Installed;

fn switch_off_first(setup: &mut econlab_model::Setup<'_>) -> Installed {
    set_status(setup, &[0], Status::Inactive)
}

fn end_first(setup: &mut econlab_model::Setup<'_>) -> Installed {
    set_status(setup, &[0], Status::Ended)
}

fn switch_off_second(setup: &mut econlab_model::Setup<'_>) -> Installed {
    set_status(setup, &[1], Status::Inactive)
}

fn with_probe(count: u32, install: InstallFn) -> Result<Model, ManifestError> {
    let mut manifest = base();
    manifest.initial[0].count = count;
    manifest.modules.insert(0, uses("probe"));
    start(manifest, vec![probe(install)])
}

#[test]
fn only_an_active_bank_counts_at_install() {
    for (case, install) in [
        ("inactive", switch_off_first as InstallFn),
        ("ended", end_first),
    ] {
        match with_probe(1, install).err() {
            Some(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "issued_money", "{case}");
                assert!(reason.contains("bank"), "{case}: {reason}");
            }
            other => panic!("{case}: expected an install refusal, got {other:?}"),
        }
    }
    // Two banks, one of them switched off: exactly one is active.
    assert!(
        with_probe(2, switch_off_second).is_ok(),
        "two banks, one inactive"
    );
}

#[test]
fn issued_money_refuses_a_money_property_named_issued_or_destroyed() {
    for name in ["issued", "destroyed"] {
        assert_refused(
            name,
            |manifest| {
                set_text(manifest, "property", name);
                change_property(manifest, "household", "money", |p| {
                    p.name = name.to_string()
                });
                manifest.initial[1].values[0].0 = name.to_string();
            },
            &[name],
        );
    }
}

#[test]
fn issued_money_refuses_a_holder_or_issuer_type_that_is_missing_or_unsuitable() {
    assert_refused(
        "holder unknown",
        |m| set_text(m, "holder", "nowhere"),
        &["nowhere"],
    );
    assert_refused(
        "issuer unknown",
        |m| set_text(m, "issuer", "nowhere"),
        &["nowhere"],
    );
    assert_refused(
        "holder lacks money",
        |m| set_text(m, "holder", "bank"),
        &["bank", "money"],
    );
}

#[test]
fn issued_money_refuses_what_fixed_money_refuses_for_the_money_property() {
    assert_refused(
        "no type has it",
        |m| set_text(m, "property", "nothing"),
        &["nothing"],
    );
    assert_refused(
        "minimum above 0",
        |m| {
            change_property(m, "household", "money", |p| {
                p.value_type = whole(Some(1), None);
                p.default = Value::Integer(1).into();
            });
        },
        &["money", "household", "minimum"],
    );
    assert_refused(
        "has a maximum",
        |m| {
            change_property(m, "household", "money", |p| {
                p.value_type = whole(Some(0), Some(100));
            });
        },
        &["money", "household", "maximum"],
    );
    assert_refused(
        "total above i64::MAX",
        |m| {
            m.initial[1] = holders("household", 1, i64::MAX);
            m.initial.push(holders("household", 1, 1));
        },
        &["money"],
    );
}

#[test]
fn the_issuer_and_the_holder_may_be_the_same_type() {
    let mut manifest = base();
    set_text(&mut manifest, "holder", "bank");
    let bank = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bank")
        .unwrap();
    bank.properties.extend(holder_type("x").properties);
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(7).into()));
    let model = start(manifest, vec![]).unwrap();
    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    // The bank's 7 and the households' 10 are all issued.
    assert_eq!(
        model.world().property(ids[0], "issued"),
        Ok(Value::Integer(17))
    );
}

#[test]
fn issued_money_conflicts_with_fixed_money_in_either_order() {
    let fixed = || {
        let mut used = uses("fixed_money");
        used.parameters = vec![("property".to_string(), Value::String("money".to_string()))];
        used
    };
    for fixed_first in [true, false] {
        let mut manifest = base();
        if fixed_first {
            manifest.modules.insert(0, fixed());
        } else {
            manifest.modules.push(fixed());
        }
        let refused = start(manifest, vec![]).err();
        assert!(
            matches!(&refused, Some(ManifestError::Conflict { .. })),
            "fixed_money first {fixed_first}: {refused:?}"
        );
    }
}

#[test]
fn the_kernel_refuses_an_unknown_period_or_a_missing_policy_phase() {
    let mut manifest = base();
    set_text(&mut manifest, "every", "fortnight");
    assert_eq!(
        start(manifest, vec![]).err(),
        Some(ManifestError::Schedule(ScheduleError::UnknownPeriod {
            process: "issued_money/policy".to_string(),
            period: "fortnight".to_string(),
        }))
    );

    let mut manifest = base();
    manifest.phases.retain(|phase| phase != "policy");
    assert_eq!(
        start(manifest, vec![]).err(),
        Some(ManifestError::Schedule(ScheduleError::UnknownPhase {
            process: "issued_money/policy".to_string(),
            phase: "policy".to_string(),
        }))
    );
}

#[test]
fn once_must_fall_on_a_tick_the_policy_runs() {
    let weekly = |once: i64| {
        move |m: &mut Manifest| {
            m.calendar.periods = vec![econlab_kernel::Period {
                name: "week".to_string(),
                ticks: 7,
            }];
            set_text(m, "every", "week");
            common::set_parameter(m, "issued_money", "once", Value::Integer(once));
        }
    };
    assert_refused("once 22, weekly", weekly(22), &["once"]);
    let mut manifest = base();
    weekly(21)(&mut manifest);
    assert!(start(manifest, vec![]).is_ok());
}

#[test]
fn every_listed_holder_type_must_exist_and_hold_money() {
    let listed = |change: fn(&mut Manifest)| {
        move |m: &mut Manifest| {
            m.entity_types.push(holder_type("firm"));
            change(m);
            set_text(m, "holder", "household,firm");
        }
    };
    assert_refused(
        "firm not declared",
        |m| set_text(m, "holder", "household,firm"),
        &["firm"],
    );
    assert_refused(
        "firm without money",
        listed(|m| without_property(m, "firm", "money")),
        &["firm"],
    );
    let mut manifest = base();
    listed(|_| {})(&mut manifest);
    assert!(start(manifest, vec![]).is_ok());
}

fn set_whole(manifest: &mut Manifest, name: &str, value: Value) {
    common::set_parameter(manifest, "issued_money", name, value);
}

#[test]
fn amount_and_scale_ppm_are_not_both_set_and_a_holder_type_is_listed_once() {
    assert_refused(
        "amount and scale_ppm",
        |m| {
            set_whole(m, "amount", Value::Integer(4));
            set_whole(m, "scale_ppm", Value::Integer(500_000));
        },
        &["scale_ppm"],
    );
    for (amount, scale) in [
        (0, Value::Integer(500_000)),
        (4, Value::Integer(0)),
        (4, Value::Null),
    ] {
        let mut manifest = base();
        set_whole(&mut manifest, "amount", Value::Integer(amount));
        set_whole(&mut manifest, "scale_ppm", scale.clone());
        assert!(
            start(manifest, vec![]).is_ok(),
            "amount {amount}, scale_ppm {scale:?}"
        );
    }
    assert_refused(
        "household listed twice",
        |m| set_text(m, "holder", "household,household"),
        &["household"],
    );
}
