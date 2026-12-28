//! The module `employment`, parameter `cut_size`: the size of each pay's wage cut, in parts per million.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::{Worker, employment_manifest};
use common::population::id;

/// One firm at this wage holding this much money, with 10 workers linked all period, `cut` = `period`
/// and `cut_size` = `wage_cut_ppm`. The firm starts with a stale 777 in `wage_cut_ppm`. Runs the
/// 21 ticks to the pay and returns the firm's (`wage_cut_ppm`, `wage`).
fn after_the_pay(wage: i64, held: i64) -> (i64, i64) {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let workers: Vec<Worker> = (0..10).map(|_| worker()).collect();
    let mut manifest = employment_manifest(wage, held, &workers);
    let text = |value: &str| Value::String(value.to_string());
    common::set_parameter(&mut manifest, "employment", "cut", text("period"));
    common::set_parameter(
        &mut manifest,
        "employment",
        "cut_size",
        text("wage_cut_ppm"),
    );
    manifest
        .entity_types
        .iter_mut()
        .find(|entity_type| entity_type.name == "firm")
        .unwrap()
        .properties
        .push(Property {
            name: "wage_cut_ppm".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    manifest.initial[0]
        .values
        .push(("wage_cut_ppm".to_string(), Value::Integer(777).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..21 {
        model.step().unwrap();
    }
    let number = |name: &str| common::number(model.world(), id(0), name);
    (number("wage_cut_ppm"), number("wage"))
}

#[test]
fn cut_size_writes_the_cut_in_parts_per_million_to_each_firm_and_zero_when_it_did_not_cut() {
    const W: i64 = 60_000_000_000;
    // (wage, money held, expected ppm); the bill is 10 workers x wage.
    let cases = [
        (W, 570_000_000_000, 50_000),
        (W, 540_000_000_000, 100_000),
        (W, 599_999_999_999, 0),
        (1, 0, 0),
        (W, 600_000_000_000, 0),
    ];
    for (wage, held, ppm) in cases {
        assert_eq!(
            after_the_pay(wage, held),
            (ppm, wage),
            "wage {wage}, held {held}"
        );
    }
}

#[test]
fn cut_size_is_refused_at_install_unless_it_names_a_writable_whole_number_firm_property() {
    let whole = ValueType::Integer {
        min: Some(0),
        max: None,
    };
    let declared = |value_type: ValueType, mutable: bool| Property {
        name: "wage_cut_ppm".to_string(),
        default: match value_type {
            ValueType::Boolean => Value::Boolean(false),
            _ => Value::Integer(0),
        }
        .into(),
        value_type,
        optional: false,
        unit: None,
        mutable,
    };
    let cases = [
        ("missing", None),
        ("immutable", Some(declared(whole.clone(), false))),
        ("not a number", Some(declared(ValueType::Boolean, true))),
    ];
    for (case, property) in cases {
        let mut manifest = employment_manifest(60, 1_000, &[]);
        common::set_parameter(
            &mut manifest,
            "employment",
            "cut_size",
            Value::String("wage_cut_ppm".to_string()),
        );
        if let Some(property) = property {
            manifest.entity_types[0].properties.push(property);
        }
        match Model::start(manifest, &catalogue()).map(|_| ()) {
            Err(econlab_model::ManifestError::Install { reason, .. }) => {
                assert!(reason.contains("cut_size"), "{case}: {reason}");
            }
            other => panic!("{case}: expected an install refusal, got {other:?}"),
        }
    }
}
