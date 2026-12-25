//! `planned_spending` refuses to install when what it uses is missing or wrong.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::planned_spending::manifest_with;
use common::{change_property, set_parameter, without_property};

const MODULE: &str = "planned_spending";

fn refusal(change: impl FnOnce(&mut Manifest)) -> Option<ManifestError> {
    let mut manifest = manifest_with(100_000_000_000, 1_000_000, (9, 10));
    change(&mut manifest);
    Model::start(manifest, &catalogue()).err()
}

/// Asserts the manifest is refused at install by the module, with a reason containing `word`.
fn assert_refused(case: &str, change: impl FnOnce(&mut Manifest), word: &str) {
    match refusal(change) {
        Some(ManifestError::Install { module, reason }) => {
            assert_eq!(module, MODULE, "{case}: {reason}");
            assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
        }
        other => panic!("{case}: expected an install refusal, got {other:?}"),
    }
}

fn text(manifest: &mut Manifest, name: &str, value: &str) {
    set_parameter(manifest, MODULE, name, Value::String(value.into()));
}

fn number(manifest: &mut Manifest, name: &str, value: i64) {
    set_parameter(manifest, MODULE, name, Value::Integer(value));
}

#[test]
fn it_refuses_a_missing_type_or_property_an_immutable_output_and_a_bad_every_or_at() {
    assert_refused("agent", |m| text(m, "agent", "nowhere"), "nowhere");
    for property in ["money", "price", "plan", "unpriced"] {
        assert_refused(
            property,
            |m| {
                without_property(m, "household", property);
                for group in &mut m.initial {
                    group.values.retain(|(known, _)| known != property);
                }
            },
            property,
        );
    }
    for property in ["plan", "unpriced"] {
        assert_refused(
            property,
            |m| change_property(m, "household", property, |p| p.mutable = false),
            property,
        );
    }
    assert_refused(
        "price not whole",
        |m| {
            change_property(m, "household", "price", |p| {
                p.value_type = econlab_kernel::ValueType::Float {
                    min: None,
                    max: None,
                };
                p.default = Value::Float(0.0).into();
            });
            for group in &mut m.initial {
                for (name, value) in &mut group.values {
                    if name == "price" {
                        *value = Value::Float(1.5).into();
                    }
                }
            }
        },
        "price",
    );
    assert_refused(
        "price optional",
        |m| change_property(m, "household", "price", |p| p.optional = true),
        "price",
    );
    assert_refused("every", |m| text(m, "every", "fortnight"), "fortnight");
    assert_refused("at", |m| text(m, "at", "middle"), "middle");
}

#[test]
fn it_refuses_an_alpha_outside_zero_to_one_and_units_below_one() {
    for (case, name, value, word) in [
        ("alpha above 1", "alpha_num", 11, "alpha"),
        ("alpha 0", "alpha_num", 0, "alpha_num"),
        ("alpha_den 0", "alpha_den", 0, "alpha_den"),
        ("price_unit 0", "price_unit", 0, "price_unit"),
        ("plan_unit 0", "plan_unit", 0, "plan_unit"),
    ] {
        match refusal(|m| number(m, name, value)) {
            Some(ManifestError::Install { module, reason }) => {
                assert_eq!(module, MODULE, "{case}: {reason}");
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
            Some(ManifestError::InvalidParameter {
                module, parameter, ..
            }) => assert_eq!(
                (module.as_str(), parameter.as_str()),
                (MODULE, name),
                "{case}"
            ),
            other => panic!("{case}: expected a refusal by {MODULE}, got {other:?}"),
        }
    }
}
