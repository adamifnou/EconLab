//! `adaptive_expectations` refuses to install when what it uses is missing or wrong.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::expectations::{manifest_of, monthly};
use common::{change_property, set_parameter, without_property};

const MODULE: &str = "adaptive_expectations";

/// Asserts the refusal is an install refusal by the module whose message contains `word`.
fn assert_refused(case: &str, change: impl FnOnce(&mut Manifest), word: &str) {
    let mut manifest = manifest_of(&[(10, 1000, 50)]);
    change(&mut manifest);
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, MODULE, "{case}: {reason}");
            assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
        }
        other => panic!("{case}: expected an install refusal, got {:?}", other.err()),
    }
}

#[test]
fn it_refuses_a_missing_type_or_property_an_immutable_expected_or_carry_and_a_speed_not_capped_at_100()
 {
    assert_refused(
        "agent missing",
        |m| set_parameter(m, MODULE, "agent", Value::String("nowhere".into())),
        "nowhere",
    );
    for name in ["observed", "expected", "carry", "speed"] {
        assert_refused(
            &format!("{name} missing"),
            |m| {
                without_property(m, "household", name);
                for group in &mut m.initial {
                    group.values.retain(|(known, _)| known != name);
                }
            },
            name,
        );
    }
    for name in ["expected", "carry"] {
        assert_refused(
            &format!("{name} immutable"),
            |m| change_property(m, "household", name, |p| p.mutable = false),
            name,
        );
    }
    for (case, max) in [("above 100", Some(101)), ("none", None)] {
        assert_refused(
            &format!("speed maximum {case}"),
            |m| {
                change_property(m, "household", "speed", |p| {
                    if let econlab_kernel::ValueType::Integer { max: cap, .. } = &mut p.value_type {
                        *cap = max;
                    }
                })
            },
            "speed",
        );
    }
}

#[test]
fn it_refuses_a_sum_that_is_missing_immutable_capped_or_optional_a_wrong_at_and_an_every_not_in_the_calendar()
 {
    let monthly_refused = |case: &str, change: &dyn Fn(&mut Manifest), word: &str| {
        let mut manifest = monthly(10, 1000, 50, None);
        change(&mut manifest);
        match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, MODULE, "{case}: {reason}");
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
            other => panic!("{case}: expected an install refusal, got {:?}", other.err()),
        }
    };
    let text = |name: &str, value: &str| {
        let (name, value) = (name.to_string(), value.to_string());
        move |m: &mut Manifest| set_parameter(m, MODULE, &name, Value::String(value.clone()))
    };
    monthly_refused("sum missing", &text("sum", "nowhere"), "nowhere");
    monthly_refused("at middle", &text("at", "middle"), "middle");
    let mut fortnightly = monthly(10, 1000, 50, None);
    text("every", "fortnight")(&mut fortnightly);
    assert!(
        matches!(
            Model::start(fortnightly, &catalogue()),
            Err(ManifestError::Schedule(_))
        ),
        "every fortnight"
    );
    monthly_refused(
        "sum immutable",
        &|m| change_property(m, "household", "total", |p| p.mutable = false),
        "total",
    );
    monthly_refused(
        "sum with a maximum",
        &|m| {
            change_property(m, "household", "total", |p| {
                if let econlab_kernel::ValueType::Integer { max, .. } = &mut p.value_type {
                    *max = Some(1000);
                }
            })
        },
        "total",
    );
    monthly_refused(
        "sum optional",
        &|m| change_property(m, "household", "total", |p| p.optional = true),
        "total",
    );
}
