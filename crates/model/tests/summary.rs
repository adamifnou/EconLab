//! The world as it stands, summed up in JSON from the kernel's generic view.

mod common;

use common::{Installed, bare_manifest, module, uses};
use econlab_kernel::{
    EntityType, Property, Resource, ResourceNature, Status, TransactionInfo, Value, ValueType,
};
use econlab_model::{EntityGroup, Manifest, Model, Setup};
use serde_json::json;

// Ends the farm with 7 acres, which holds 3 grain: it has to hand the grain back first.
fn install_retire(setup: &mut Setup<'_>) -> Installed {
    let world = setup.world();
    let farms: Vec<_> = world.living("Farm").collect();
    let retired = farms
        .into_iter()
        .find(|id| world.property(*id, "acres") == Ok(Value::Integer(7)))
        .unwrap();
    let mut tx = world.begin(TransactionInfo {
        kind: "retire".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    tx.remove(retired, "grain", 3)?;
    tx.set_status(retired, Status::Ended)?;
    tx.commit()?;
    Ok(())
}

fn property(name: &str, value_type: ValueType, default: Value) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: false,
        default: default.into(),
        unit: None,
        mutable: true,
    }
}

fn resource(name: &str) -> Resource {
    Resource {
        name: name.to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

fn group(entity_type: &str, values: Vec<(&str, Value)>, stocks: Vec<(&str, i64)>) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count: 1,
        values: values
            .into_iter()
            .map(|(n, v)| (n.to_string(), v.into()))
            .collect(),
        stocks: stocks
            .into_iter()
            .map(|(n, a)| (n.to_string(), a))
            .collect(),
    }
}

fn farm(acres: i64, yield_: f64, grain: i64) -> EntityGroup {
    group(
        "Farm",
        vec![
            ("acres", Value::Integer(acres)),
            ("yield", Value::Float(yield_)),
            ("label", Value::String("x".to_string())),
        ],
        vec![("grain", grain)],
    )
}

fn mill(workers: i64) -> EntityGroup {
    group(
        "Mill",
        vec![("workers", Value::Integer(workers))],
        vec![("grain", 2), ("tools", 1)],
    )
}

#[test]
fn the_summary_counts_living_entities_only_and_sums_and_averages_their_numbers() {
    let int = || ValueType::Integer {
        min: None,
        max: None,
    };
    let manifest = Manifest {
        modules: vec![uses("retire")],
        entity_types: vec![
            EntityType {
                name: "Farm".to_string(),
                version: 1,
                properties: vec![
                    property("acres", int(), Value::Integer(0)),
                    property(
                        "yield",
                        ValueType::Float {
                            min: None,
                            max: None,
                        },
                        Value::Float(0.0),
                    ),
                    property("label", ValueType::String, Value::String(String::new())),
                ],
            },
            EntityType {
                name: "Mill".to_string(),
                version: 1,
                properties: vec![property("workers", int(), Value::Integer(0))],
            },
            EntityType {
                name: "Pond".to_string(),
                version: 1,
                properties: vec![property("depth", int(), Value::Integer(0))],
            },
        ],
        resources: vec![resource("grain"), resource("tools"), resource("salt")],
        // The 7-acre farm is the one `retire` ends.
        initial: vec![
            farm(10, 1.5, 6),
            farm(4, 0.5, 5),
            farm(7, 3.0, 3),
            mill(3),
            mill(8),
        ],
        ..bare_manifest()
    };
    let catalogue = [module("retire", install_retire)];
    let mut model = Model::start(manifest, &catalogue).unwrap();
    model.step().unwrap();

    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();

    // Shapes: whole-number sums are JSON integers; decimal sums and every mean are JSON decimals.
    // A type with nobody living has a sum of 0 and a mean of null. Text properties are left out.
    // Every declared resource is listed, even one nobody holds.
    assert_eq!(
        summary,
        json!({
            "tick": 1,
            "living": {"Farm": 2, "Mill": 2, "Pond": 0},
            "stocks": {"grain": 15, "tools": 2, "salt": 0},
            "properties": {
                "Farm": {
                    "acres": {"sum": 14, "mean": 7.0},
                    "yield": {"sum": 2.0, "mean": 1.0}
                },
                "Mill": {
                    "workers": {"sum": 11, "mean": 5.5}
                },
                "Pond": {
                    "depth": {"sum": 0, "mean": null}
                }
            }
        })
    );
}

#[test]
fn an_overflowing_whole_number_sum_reads_null_and_the_rest_is_still_right() {
    let int = || ValueType::Integer {
        min: None,
        max: None,
    };
    let manifest = Manifest {
        entity_types: vec![EntityType {
            name: "Vault".to_string(),
            version: 1,
            properties: vec![
                property("gold", int(), Value::Integer(0)),
                property("coins", int(), Value::Integer(0)),
            ],
        }],
        resources: vec![resource("grain")],
        initial: vec![
            group(
                "Vault",
                vec![
                    ("gold", Value::Integer(i64::MAX)),
                    ("coins", Value::Integer(1)),
                ],
                vec![("grain", 4)],
            ),
            group(
                "Vault",
                vec![
                    ("gold", Value::Integer(i64::MAX)),
                    ("coins", Value::Integer(2)),
                ],
                vec![("grain", 5)],
            ),
        ],
        ..bare_manifest()
    };
    let model = Model::start(manifest, &[]).unwrap();

    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();

    // The sum does not fit, so neither it nor the mean can be told: both read null.
    assert_eq!(
        summary,
        json!({
            "tick": 0,
            "living": {"Vault": 2},
            "stocks": {"grain": 9},
            "properties": {
                "Vault": {
                    "gold": {"sum": null, "mean": null},
                    "coins": {"sum": 3, "mean": 1.5}
                }
            }
        })
    );
}

#[test]
fn nulls_are_left_out_of_sums_and_means_and_a_fitting_total_is_exact_whatever_the_order() {
    let optional = |name: &str, value_type| Property {
        optional: true,
        ..property(name, value_type, Value::Null)
    };
    let manifest = Manifest {
        entity_types: vec![
            EntityType {
                name: "Ledger".to_string(),
                version: 1,
                properties: vec![
                    optional(
                        "bonus",
                        ValueType::Integer {
                            min: None,
                            max: None,
                        },
                    ),
                    optional(
                        "rate",
                        ValueType::Float {
                            min: None,
                            max: None,
                        },
                    ),
                ],
            },
            EntityType {
                name: "Vault".to_string(),
                version: 1,
                properties: vec![property(
                    "gold",
                    ValueType::Integer {
                        min: None,
                        max: None,
                    },
                    Value::Integer(0),
                )],
            },
        ],
        // Entities are created, and so read, in this order: the running gold total passes
        // i64::MAX after the second vault, then comes back down.
        initial: vec![
            group(
                "Ledger",
                vec![("bonus", Value::Integer(10)), ("rate", Value::Float(1.5))],
                vec![],
            ),
            group("Ledger", vec![], vec![]),
            group("Vault", vec![("gold", Value::Integer(i64::MAX))], vec![]),
            group("Vault", vec![("gold", Value::Integer(1))], vec![]),
            group("Vault", vec![("gold", Value::Integer(-5))], vec![]),
        ],
        ..bare_manifest()
    };
    let model = Model::start(manifest, &[]).unwrap();

    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();

    // The empty ledger has null in both, so it counts as living but is left out of the figures.
    assert_eq!(summary["living"], json!({"Ledger": 2, "Vault": 3}));
    assert_eq!(
        summary["properties"]["Ledger"],
        json!({
            "bonus": {"sum": 10, "mean": 10.0},
            "rate": {"sum": 1.5, "mean": 1.5}
        })
    );
    // The total fits even though the running one did not; the mean is a third of it.
    assert_eq!(
        summary["properties"]["Vault"]["gold"]["sum"],
        json!(i64::MAX - 4)
    );
    let mean = summary["properties"]["Vault"]["gold"]["mean"]
        .as_f64()
        .unwrap();
    assert!((mean / ((i64::MAX - 4) as f64 / 3.0) - 1.0).abs() < 1e-12);
}
