//! Modules refuse to install when what they use is missing or wrong.

use econlab_kernel::{Resource, Value, ValueType};
use econlab_model::ManifestError;

mod common;
use common::{
    assert_refused, assert_refused_because, change_property, refusal, set_parameter,
    without_property,
};

#[test]
fn a_module_refuses_to_install_when_a_type_resource_or_property_it_uses_is_missing() {
    let parameters = [
        ("subsistence", vec!["household", "labour", "good"]),
        ("recipe", vec!["producer", "labour", "good"]),
        (
            "administrative_allocation",
            vec!["household", "producer", "labour", "good"],
        ),
    ];
    for (module, names) in parameters {
        for name in names {
            assert_refused(
                module,
                &format!("{name} unknown"),
                |manifest| {
                    set_parameter(manifest, module, name, Value::String("nowhere".to_string()));
                },
                "nowhere",
            );
        }
    }

    let properties = [
        (
            "subsistence",
            vec!["need", "hours", "wanted", "urgent", "unmet"],
        ),
        ("administrative_allocation", vec!["wanted", "urgent"]),
    ];
    for (module, names) in properties {
        for name in names {
            assert_refused(
                module,
                &format!("property {name} missing"),
                |manifest| without_property(manifest, "household", name),
                name,
            );
        }
    }
}

#[test]
fn administrative_allocation_installs_when_households_have_only_wanted_and_urgent() {
    let installed = refusal("administrative_allocation", |manifest| {
        for property in ["need", "hours", "unmet"] {
            without_property(manifest, "household", property);
        }
    });
    assert_eq!(installed, None);
}

type Change = Box<dyn Fn(&mut econlab_kernel::Property)>;

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

#[test]
fn a_module_refuses_a_property_that_is_not_a_required_whole_number_from_zero_or_that_it_sets_wrongly()
 {
    let properties = [
        (
            "subsistence",
            vec!["need", "hours", "wanted", "urgent", "unmet"],
        ),
        ("administrative_allocation", vec!["wanted", "urgent"]),
    ];
    for (module, names) in properties {
        for name in names {
            let wrong_forms: [(&str, &str, Change); 4] = [
                (
                    "not a whole number",
                    "whole number",
                    Box::new(|p| {
                        p.value_type = ValueType::Float {
                            min: Some(0.0),
                            max: None,
                        };
                        p.default = Value::Float(0.0);
                    }),
                ),
                ("optional", "optional", Box::new(|p| p.optional = true)),
                (
                    "no minimum",
                    "minimum",
                    Box::new(|p| p.value_type = whole(None, None)),
                ),
                (
                    "minimum -1",
                    "minimum",
                    Box::new(|p| p.value_type = whole(Some(-1), None)),
                ),
            ];
            for (case, cause, wrong) in wrong_forms {
                assert_refused_because(
                    module,
                    &format!("{name} {case}"),
                    |manifest| change_property(manifest, "household", name, wrong),
                    name,
                    cause,
                );
            }
        }
    }
    // Only subsistence sets wanted, urgent and unmet.
    for name in ["wanted", "urgent", "unmet"] {
        assert_refused_because(
            "subsistence",
            &format!("{name} immutable"),
            |manifest| change_property(manifest, "household", name, |p| p.mutable = false),
            name,
            "immutable",
        );
        assert_refused_because(
            "subsistence",
            &format!("{name} with a maximum"),
            |manifest| {
                change_property(manifest, "household", name, |p| {
                    p.value_type = whole(Some(0), Some(100));
                });
            },
            name,
            "maximum",
        );
    }
}

#[test]
fn a_module_allows_what_it_does_not_set_to_be_immutable_or_capped() {
    let subsistence = refusal("subsistence", |manifest| {
        for name in ["need", "hours"] {
            change_property(manifest, "household", name, |p| {
                p.mutable = false;
                p.value_type = whole(Some(0), Some(100));
            });
        }
        change_property(manifest, "household", "need", |p| {
            p.value_type = whole(Some(1), None);
            p.default = Value::Integer(1);
        });
    });
    assert_eq!(subsistence, None);

    for name in ["wanted", "urgent"] {
        let allocation = refusal("administrative_allocation", |manifest| {
            change_property(manifest, "household", name, |p| p.mutable = false);
        });
        assert_eq!(allocation, None, "{name} immutable");
        let allocation = refusal("administrative_allocation", |manifest| {
            change_property(manifest, "household", name, |p| {
                p.value_type = whole(Some(0), Some(100));
            });
        });
        assert_eq!(allocation, None, "{name} capped");
    }
}

#[test]
fn a_module_refuses_two_types_or_two_resources_that_are_the_same() {
    let same = |name: &str| Value::String(name.to_string());
    assert_refused(
        "administrative_allocation",
        "household and producer the same type",
        |manifest| {
            let module = "administrative_allocation";
            set_parameter(manifest, module, "household", same("household"));
            set_parameter(manifest, module, "producer", same("household"));
        },
        "household",
    );
    for module in ["subsistence", "recipe", "administrative_allocation"] {
        assert_refused(
            module,
            "labour and good the same resource",
            |manifest| {
                set_parameter(manifest, module, "labour", same("bread"));
                set_parameter(manifest, module, "good", same("bread"));
            },
            "bread",
        );
    }
}

fn flag(
    manifest: &mut econlab_model::Manifest,
    resource: &str,
    change: impl FnOnce(&mut Resource),
) {
    let found = manifest
        .resources
        .iter_mut()
        .find(|known| known.name == resource)
        .unwrap();
    change(found);
}

#[test]
fn allocation_needs_both_resources_transferable_and_recipe_its_labour_transformable() {
    for resource in ["labour", "bread"] {
        assert_refused_because(
            "administrative_allocation",
            &format!("{resource} not transferable"),
            |manifest| flag(manifest, resource, |r| r.transferable = false),
            resource,
            "transferable",
        );
    }
    // The kernel restricts only what a transformation uses up, so only the labour counts.
    assert_refused_because(
        "recipe",
        "labour not transformable",
        |manifest| flag(manifest, "labour", |r| r.transformable = false),
        "labour",
        "transformable",
    );
}

#[test]
fn recipe_installs_when_only_its_good_is_not_transformable() {
    let installed = refusal("recipe", |manifest| {
        flag(manifest, "bread", |r| r.transformable = false);
    });
    assert_eq!(installed, None);
}

#[test]
fn parameters_below_their_minimum_are_refused() {
    let cases = [
        ("recipe", "labour_per_batch", 0),
        ("recipe", "good_per_batch", 0),
        ("subsistence", "reserve", -1),
    ];
    for (module, parameter, value) in cases {
        let refused = refusal(module, |manifest| {
            set_parameter(manifest, module, parameter, Value::Integer(value));
        });
        assert!(
            matches!(
                &refused,
                Some(ManifestError::InvalidParameter { module: m, parameter: p, .. })
                    if m == module && p == parameter
            ),
            "{module} {parameter} {value}: {refused:?}"
        );
    }
}

#[test]
fn a_module_allows_the_flags_it_does_not_use_to_be_off() {
    let allocation = refusal("administrative_allocation", |manifest| {
        for resource in ["labour", "bread"] {
            flag(manifest, resource, |r| r.transformable = false);
        }
    });
    assert_eq!(allocation, None);
    let recipe = refusal("recipe", |manifest| {
        for resource in ["labour", "bread"] {
            flag(manifest, resource, |r| r.transferable = false);
        }
    });
    assert_eq!(recipe, None);
    let subsistence = refusal("subsistence", |manifest| {
        for resource in ["labour", "bread"] {
            flag(manifest, resource, |r| {
                r.transferable = false;
                r.transformable = false;
            });
        }
    });
    assert_eq!(subsistence, None);
}
