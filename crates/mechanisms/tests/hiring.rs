//! The optional `hiring` cap of `posted_prices` and `adjusting_prices` (ticket 16, Scope 1).

use econlab_kernel::{Property, Value, ValueType};
use econlab_model::Manifest;

mod common;
use common::{adjusting_manifest, market_manifest, run, set_parameter};

/// Gives the bakery a `hiring` property holding `cap` and names it in `module`'s parameters.
fn capped(mut manifest: Manifest, module: &str, cap: i64) -> Manifest {
    set_parameter(
        &mut manifest,
        module,
        "hiring",
        Value::String("hiring".to_string()),
    );
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap();
    bakery.properties.push(Property {
        name: "hiring".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    });
    let group = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "bakery")
        .unwrap();
    group
        .values
        .push(("hiring".to_string(), Value::Integer(cap).into()));
    manifest
}

// One household offers 5 hours at a wage of 1; the bakery holds 100, enough for all 5.
// Its `hiring` of 3 is lower, so it hires exactly 3 hours and pays 3.

#[test]
fn posted_prices_hires_no_more_hours_than_the_hiring_property() {
    let manifest = market_manifest(1, 1, 1, &[(0, 0, 5)], &[(100, 0)]);
    let day = run(capped(manifest, "posted_prices", 3));
    assert_eq!(day.got("hire")[1], 3);
    assert_eq!(day.gave("hire")[0], 3);
}

#[test]
fn adjusting_prices_hires_no_more_hours_than_the_hiring_property() {
    let manifest = adjusting_manifest((0, 0), 1, &[(0, 0, 5, 1)], &[(100, 0, 1)]);
    let day = run(capped(manifest, "adjusting_prices", 3));
    assert_eq!(day.got("hire")[1], 3);
    assert_eq!(day.gave("hire")[0], 3);
}
