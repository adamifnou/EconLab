//! Ticket 123: `bank` with a `collateral` resource installs only with the parameters it needs.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::bank::collateral_world;
use common::without_property;

fn set_bank(manifest: &mut Manifest, name: &str, value: Option<Value>) {
    let bank = manifest.modules.iter_mut().find(|m| m.id == "bank").unwrap();
    bank.parameters.retain(|(held, _)| held != name);
    if let Some(value) = value {
        bank.parameters.push((name.to_string(), value));
    }
}

fn whole(n: i64) -> Option<Value> {
    Some(Value::Integer(n))
}

fn text(s: &str) -> Option<Value> {
    Some(Value::String(s.to_string()))
}

type Row = (&'static str, fn(&mut Manifest), &'static str);

/// Each change to the collateral world is refused by `bank`, and the reason names the word.
const REFUSED: &[Row] = &[
    (
        "the claim type lacks pledged",
        |m| without_property(m, "loan", "pledged"),
        "pledged",
    ),
    ("ltv_bp is missing", |m| set_bank(m, "ltv_bp", None), "ltv_bp"),
    ("ltv_bp is 0", |m| set_bank(m, "ltv_bp", whole(0)), "ltv_bp"),
    (
        "ltv_bp is above 10,000",
        |m| set_bank(m, "ltv_bp", whole(10_001)),
        "ltv_bp",
    ),
    (
        "the resource is unknown",
        |m| set_bank(m, "collateral", text("ghost")),
        "ghost",
    ),
    (
        "the resource is not storable",
        |m| set_bank(m, "collateral", text("idea")),
        "idea",
    ),
    ("worker is missing", |m| set_bank(m, "worker", None), "worker"),
    ("wage is missing", |m| set_bank(m, "wage", None), "wage"),
    (
        "labour_per_capital is 0",
        |m| set_bank(m, "labour_per_capital", whole(0)),
        "labour_per_capital",
    ),
];

#[test]
fn collateral_installs_when_valid_and_each_wrong_setup_is_refused_naming_the_problem() {
    assert!(Model::start(collateral_world(), &catalogue()).is_ok());
    let mut wrong = vec![];
    for (case, change, word) in REFUSED {
        let mut manifest = collateral_world();
        change(&mut manifest);
        let (module, said) = match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => (module, reason),
            Err(ManifestError::MissingParameter { module, parameter })
            | Err(ManifestError::InvalidParameter {
                module, parameter, ..
            }) => (module, parameter),
            other => {
                wrong.push(format!("{case}: expected a refusal, got {:?}", other.err()));
                continue;
            }
        };
        if module != "bank" || !said.contains(word) {
            wrong.push(format!("{case}: {module}: {said:?}, wanted bank naming {word:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
