//! Modules refuse to install when what they use is missing or wrong.

use econlab_kernel::Value;

mod common;
use common::{assert_refused, refusal, set_parameter, without_property};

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
