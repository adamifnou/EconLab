//! Modules refuse to install when what they use is missing or wrong.

use econlab_kernel::{Value, ValueType};

mod common;
use common::{assert_refused, change_property, refusal, set_parameter, without_property};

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
        ("subsistence", vec!["need", "hours", "wanted", "unmet"]),
        ("administrative_allocation", vec!["wanted"]),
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
fn administrative_allocation_installs_when_households_have_only_wanted() {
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
        ("subsistence", vec!["need", "hours", "wanted", "unmet"]),
        ("administrative_allocation", vec!["wanted"]),
    ];
    for (module, names) in properties {
        for name in names {
            let wrong_forms: [(&str, Change); 4] = [
                (
                    "not a whole number",
                    Box::new(|p| {
                        p.value_type = ValueType::Float {
                            min: Some(0.0),
                            max: None,
                        };
                        p.default = Value::Float(0.0);
                    }),
                ),
                ("optional", Box::new(|p| p.optional = true)),
                ("no minimum", Box::new(|p| p.value_type = whole(None, None))),
                (
                    "minimum -1",
                    Box::new(|p| p.value_type = whole(Some(-1), None)),
                ),
            ];
            for (case, wrong) in wrong_forms {
                assert_refused(
                    module,
                    &format!("{name} {case}"),
                    |manifest| change_property(manifest, "household", name, wrong),
                    name,
                );
            }
        }
    }
    // Only subsistence sets wanted and unmet.
    for name in ["wanted", "unmet"] {
        assert_refused(
            "subsistence",
            &format!("{name} immutable"),
            |manifest| change_property(manifest, "household", name, |p| p.mutable = false),
            name,
        );
        assert_refused(
            "subsistence",
            &format!("{name} with a maximum"),
            |manifest| {
                change_property(manifest, "household", name, |p| {
                    p.value_type = whole(Some(0), Some(100));
                });
            },
            name,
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

    let allocation = refusal("administrative_allocation", |manifest| {
        change_property(manifest, "household", "wanted", |p| p.mutable = false);
    });
    assert_eq!(allocation, None);
    let allocation = refusal("administrative_allocation", |manifest| {
        change_property(manifest, "household", "wanted", |p| {
            p.value_type = whole(Some(0), Some(100));
        });
    });
    assert_eq!(allocation, None);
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
