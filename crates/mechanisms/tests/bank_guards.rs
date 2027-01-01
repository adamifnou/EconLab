//! Only the bank moves the bank's totals and its claims; overflow stops the run.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, GroupValue, Manifest, Model, Rule, Spread};

mod common;
use common::bank::bank_world;

fn rule_on(entity_type: &str, property: &str) -> Rule {
    serde_json::from_value(serde_json::json!({
        "id": "tamper",
        "name": "Tamper",
        "description": "Changes a record the bank keeps.",
        "active": true,
        "phase": "planning",
        "priority": 0,
        "policy": "priority",
        "entity_type": entity_type,
        "when": {"property": property, "compare": ">=", "value": 0},
        "then": {"property": property, "action": "add", "value": 500}
    }))
    .unwrap()
}

#[test]
fn a_rule_on_the_banks_totals_or_a_claims_amounts_is_refused() {
    let mut unguarded = vec![];
    for (entity_type, property) in [
        ("lender", "issued"),
        ("lender", "destroyed"),
        ("loan", "principal"),
        ("loan", "arrears"),
        ("loan", "remainder"),
        ("loan", "accrued_since"),
        ("loan", "rate_bp"),
    ] {
        let manifest = Manifest {
            rules: vec![rule_on(entity_type, property)],
            ..bank_world()
        };
        match Model::start(manifest, &catalogue()) {
            Ok(_) => unguarded.push(format!("{entity_type}.{property}: accepted")),
            Err(error) => {
                let error = error.to_string();
                let named = error.contains("tamper")
                    && error.contains(property)
                    && error.contains("guards");
                if !named {
                    unguarded.push(format!("{entity_type}.{property}: {error}"));
                }
            }
        }
    }
    assert!(unguarded.is_empty(), "{unguarded:#?}");
}

#[test]
fn interest_too_large_for_a_whole_number_stops_the_run_and_never_wraps() {
    // A claim of 4e18 at 1e9 bp: 4e18 x 1e9 x 30 / 3,600,000 is about 3e22, which fits an i128 but
    // not an i64.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            (
                "principal".to_string(),
                Value::Integer(4_000_000_000_000_000_000).into(),
            ),
            ("rate_bp".to_string(), Value::Integer(1_000_000_000).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for day in 1..30 {
        assert_eq!(model.step(), Ok(day));
    }
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("too large"), "{error}");
}
