//! The catalogue described as JSON, in the same vocabulary as manifest files.

mod common;

use common::module;
use econlab_kernel::{Value, ValueType};
use econlab_model::{Category, Interface, Parameter, describe_catalogue};
use serde_json::json;

fn interface(name: &str, version: u32) -> Interface {
    Interface {
        name: name.to_string(),
        version,
    }
}

#[test]
fn the_catalogue_is_described_in_manifest_shapes() {
    let mut first = module("market", |_| Ok(()));
    first.version = 3;
    first.categories = vec![Category::Allocation, Category::Finance];
    first.provides = vec![interface("prices", 2)];
    first.requires = vec![interface("goods", 1), interface("labour", 4)];
    first.conflicts = vec!["barter".to_string()];
    first.parameters = vec![
        Parameter {
            name: "rate".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            default: Some(Value::Integer(5)),
            unit: Some("percent".to_string()),
            per_agent: false,
        },
        Parameter {
            name: "mode".to_string(),
            value_type: ValueType::Enumeration {
                allowed: vec!["open".to_string(), "closed".to_string()],
            },
            default: Some(Value::Enumeration("open".to_string())),
            unit: None,
            per_agent: false,
        },
        Parameter {
            name: "ratio".to_string(),
            value_type: ValueType::Float {
                min: Some(0.5),
                max: Some(2.0),
            },
            default: Some(Value::Float(1.5)),
            unit: None,
            per_agent: false,
        },
    ];

    let mut second = module("bakery", |_| Ok(()));
    second.parameters = vec![
        Parameter {
            name: "good".to_string(),
            value_type: ValueType::String,
            default: None,
            unit: None,
            per_agent: false,
        },
        Parameter {
            name: "owner".to_string(),
            value_type: ValueType::Reference,
            default: Some(Value::Null),
            unit: Some("household".to_string()),
            per_agent: false,
        },
        Parameter {
            name: "open".to_string(),
            value_type: ValueType::Boolean,
            default: Some(Value::Boolean(true)),
            unit: None,
            per_agent: false,
        },
    ];

    let text = describe_catalogue(&[first, second]);
    let described: serde_json::Value = serde_json::from_str(&text).unwrap();

    // "default": null means the manifest must set it; "Null" means it defaults to null.
    // "unit": null means no unit.
    assert_eq!(
        described,
        json!([
            {
                "id": "market",
                "version": 3,
                "categories": ["Allocation", "Finance"],
                "provides": [{"name": "prices", "version": 2}],
                "requires": [
                    {"name": "goods", "version": 1},
                    {"name": "labour", "version": 4}
                ],
                "conflicts": ["barter"],
                "parameters": [
                    {
                        "name": "rate",
                        "value_type": {"Integer": {"min": 0, "max": null}},
                        "default": {"Integer": 5},
                        "unit": "percent"
                    },
                    {
                        "name": "mode",
                        "value_type": {"Enumeration": {"allowed": ["open", "closed"]}},
                        "default": {"Enumeration": "open"},
                        "unit": null
                    },
                    {
                        "name": "ratio",
                        "value_type": {"Float": {"min": 0.5, "max": 2.0}},
                        "default": {"Float": 1.5},
                        "unit": null
                    }
                ]
            },
            {
                "id": "bakery",
                "version": 1,
                "categories": [],
                "provides": [],
                "requires": [],
                "conflicts": [],
                "parameters": [
                    {
                        "name": "good",
                        "value_type": "String",
                        "default": null,
                        "unit": null
                    },
                    {
                        "name": "owner",
                        "value_type": "Reference",
                        "default": "Null",
                        "unit": "household"
                    },
                    {
                        "name": "open",
                        "value_type": "Boolean",
                        "default": {"Boolean": true},
                        "unit": null
                    }
                ]
            }
        ])
    );
}
