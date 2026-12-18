//! Rules read money but never change it: the money modules guard their property.

use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Manifest, Model, Rule};

mod common;
use common::issuing;

fn money_rule() -> Rule {
    serde_json::from_value(serde_json::json!({
        "id": "print-money",
        "name": "Print money",
        "description": "Every household gets 1 more.",
        "active": true,
        "phase": "planning",
        "priority": 0,
        "policy": "priority",
        "entity_type": "household",
        "when": {"property": "money", "compare": ">=", "value": 0},
        "then": {"property": "money", "action": "add", "value": 1}
    }))
    .unwrap()
}

#[test]
fn a_rule_that_changes_money_is_refused_under_fixed_money_and_under_issued_money() {
    let fixed = money_village();
    let issued = issuing(money_village(), "household", 0);
    for (module, manifest) in [("fixed_money", fixed), ("issued_money", issued)] {
        assert!(
            manifest.modules.iter().any(|used| used.id == module),
            "{module} is not installed"
        );
        let manifest = Manifest {
            rules: vec![money_rule()],
            ..manifest
        };

        let error = Model::start(manifest, &catalogue())
            .err()
            .unwrap_or_else(|| panic!("{module}: start accepted a rule that changes money"))
            .to_string();

        assert!(error.contains("print-money"), "{module}: {error}");
        assert!(error.contains("money"), "{module}: {error}");
    }
}
