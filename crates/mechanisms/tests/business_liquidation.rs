//! `business` sells the capital of closing businesses to producers that sold out, at a
//! discount, when `liquidation` is set (ticket 46).

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::market_modules;
use common::set_parameter;

fn whole_property(name: &str, min: i64, default: i64) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(min),
            max: None,
        },
        optional: false,
        default: Value::Integer(default).into(),
        unit: None,
        mutable: true,
    }
}

/// The bakery world with a `labourer` type that asks a `wage`, and `worker` and `wage` set.
fn world() -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 8,
        bread: 0,
        capital: 10,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    for (name, value) in [
        ("worker", Value::String("labourer".to_string())),
        ("wage", Value::String("wage".to_string())),
    ] {
        set_parameter(&mut manifest, "business", name, value);
    }
    manifest.entity_types.push(EntityType {
        name: "labourer".to_string(),
        version: 1,
        properties: vec![whole_property("wage", 1, 1)],
    });
    manifest.initial.push(EntityGroup {
        entity_type: "labourer".to_string(),
        count: 1,
        values: vec![("wage".to_string(), Value::Integer(10).into())],
        stocks: vec![],
    });
    manifest
}

fn with_liquidation(mut manifest: Manifest, value: Value) -> Manifest {
    set_parameter(&mut manifest, "business", "liquidation", value);
    manifest
}

#[test]
fn liquidation_from_1_to_100_installs_with_worker_and_wage() {
    for value in [1, 30, 100] {
        let manifest = with_liquidation(world(), Value::Integer(value));
        if let Err(error) = Model::start(manifest, &market_modules()) {
            panic!("liquidation {value}: {error:?}");
        }
    }
}

#[test]
fn liquidation_outside_1_to_100_is_refused() {
    for value in [0, 101, -1] {
        let manifest = with_liquidation(world(), Value::Integer(value));
        match Model::start(manifest, &market_modules()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "business", "liquidation {value}: {reason}");
                assert!(reason.contains("liquidation"), "{value}: {reason:?}");
            }
            Err(other) => panic!("liquidation {value}: expected an install refusal, got {other:?}"),
            Ok(_) => panic!("liquidation {value} installed"),
        }
    }
}

#[test]
fn liquidation_refuses_when_worker_or_wage_is_missing_naming_each() {
    for missing in [&["worker"][..], &["wage"], &["worker", "wage"]] {
        let mut manifest = with_liquidation(world(), Value::Integer(30));
        for name in missing {
            set_parameter(&mut manifest, "business", name, Value::Null);
        }
        match Model::start(manifest, &market_modules()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "business", "{missing:?}: {reason}");
                for word in missing {
                    assert!(reason.contains(word), "{missing:?}: {reason:?} lacks {word:?}");
                }
            }
            Err(other) => panic!("{missing:?}: expected an install refusal, got {other:?}"),
            Ok(_) => panic!("{missing:?}: installed"),
        }
    }
}
