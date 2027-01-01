//! `bank` is in the catalogue, and refuses to install beside `fixed_money` or in a wrong world.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::bank::bank_world;
use common::{uses, without_property};

#[test]
fn bank_is_listed_and_conflicts_with_fixed_money() {
    assert!(catalogue().iter().any(|module| module.id == "bank"));

    // `fixed_money` in place of `issued_money`, so that nothing but `bank` can conflict with it.
    let mut manifest = bank_world();
    let mut fixed = uses("fixed_money");
    fixed.parameters = vec![("property".to_string(), Value::String("money".to_string()))];
    manifest.modules[0] = fixed;
    let refused = Model::start(manifest, &catalogue()).err();
    assert!(
        matches!(&refused, Some(ManifestError::Conflict { module, with })
            if (module == "bank" && with == "fixed_money")
                || (module == "fixed_money" && with == "bank")),
        "{refused:?}"
    );
}

fn lender_group(manifest: &mut Manifest) -> &mut econlab_model::EntityGroup {
    manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "lender")
        .unwrap()
}

fn set_accounting(manifest: &mut Manifest, name: &str, value: &str) {
    let accounting = manifest.modules.iter_mut().find(|m| m.id == "accounting");
    for (parameter, held) in &mut accounting.unwrap().parameters {
        if parameter == name {
            *held = Value::String(value.to_string());
        }
    }
}

fn lender_holds_money(manifest: &mut Manifest) {
    let money = Property {
        name: "money".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    };
    let lender = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "lender")
        .unwrap();
    lender.properties.push(money);
}

fn no_bank(manifest: &mut Manifest) {
    lender_group(manifest).count = 0;
}

fn two_banks(manifest: &mut Manifest) {
    lender_group(manifest).count = 2;
}

fn no_year(manifest: &mut Manifest) {
    let bank = manifest.modules.iter_mut().find(|m| m.id == "bank");
    bank.unwrap().parameters.retain(|(name, _)| name != "year");
}

fn claim_lacks_arrears(manifest: &mut Manifest) {
    without_property(manifest, "loan", "arrears");
}

fn no_accounting(manifest: &mut Manifest) {
    manifest.modules.retain(|used| used.id != "accounting");
}

fn accounting_names_another_claim_type(manifest: &mut Manifest) {
    let mut other = manifest
        .entity_types
        .iter()
        .find(|entity| entity.name == "loan")
        .unwrap()
        .clone();
    other.name = "other_loan".to_string();
    manifest.entity_types.push(other);
    set_accounting(manifest, "claim", "other_loan");
}

fn accounting_omits_the_bank_issuer(manifest: &mut Manifest) {
    set_accounting(manifest, "issuer", "bank");
    // Accounting itself refuses a `bank` that is not among its issuers.
    let accounting = manifest.modules.iter_mut().find(|m| m.id == "accounting");
    accounting
        .unwrap()
        .parameters
        .retain(|(name, _)| name != "bank");
}

fn set_issued_money(manifest: &mut Manifest, issuer: &str) {
    let issued_money = manifest.modules.iter_mut().find(|m| m.id == "issued_money");
    for (parameter, held) in &mut issued_money.unwrap().parameters {
        if parameter == "issuer" {
            *held = Value::String(issuer.to_string());
        }
    }
}

/// `issued_money` lists only the state issuer; accounting still lists the bank type too.
fn issued_money_omits_the_bank_type(manifest: &mut Manifest) {
    set_issued_money(manifest, "bank");
}

/// Both list only the state issuer, and accounting names no bank, so accounting accepts it.
fn both_omit_the_bank_type(manifest: &mut Manifest) {
    issued_money_omits_the_bank_type(manifest);
    set_accounting(manifest, "issuer", "bank");
    let accounting = manifest.modules.iter_mut().find(|m| m.id == "accounting");
    accounting
        .unwrap()
        .parameters
        .retain(|(name, _)| name != "bank");
}

fn accounting_omits_the_state_issuer(manifest: &mut Manifest) {
    set_accounting(manifest, "issuer", "lender");
}

/// The bank is listed first, so `issued_money` records the starting money on it.
fn the_bank_is_listed_first(manifest: &mut Manifest) {
    set_issued_money(manifest, "lender,bank");
    set_accounting(manifest, "issuer", "lender,bank");
}

fn owner_holds_less_than_the_capital(manifest: &mut Manifest) {
    let bank = manifest.modules.iter_mut().find(|m| m.id == "bank");
    for (name, value) in &mut bank.unwrap().parameters {
        if name == "capital" {
            *value = Value::Integer(6000);
        }
    }
}

type Row = (&'static str, fn(&mut Manifest), &'static str, &'static str);

/// Each mutation of the world is refused at install by the module shown, and the reason names
/// the word. `issued_money` installs first and already needs exactly one active issuer of each
/// type it names, so it refuses the two bank-count rows; the kernel refuses a missing `year`.
const REFUSED: &[Row] = &[
    (
        "the bank type holds money",
        lender_holds_money,
        "bank",
        "money",
    ),
    ("no active bank", no_bank, "issued_money", "active"),
    ("two active banks", two_banks, "issued_money", "active"),
    ("year is missing", no_year, "bank", "year"),
    (
        "the claim type lacks arrears",
        claim_lacks_arrears,
        "bank",
        "arrears",
    ),
    ("accounting is missing", no_accounting, "bank", "accounting"),
    (
        "accounting names another claim type",
        accounting_names_another_claim_type,
        "bank",
        "claim",
    ),
    (
        "the owner holds less than the capital",
        owner_holds_less_than_the_capital,
        "bank",
        "owner",
    ),
    (
        "accounting does not list the bank as an issuer",
        accounting_omits_the_bank_issuer,
        "bank",
        "issuer",
    ),
    (
        "issued_money does not list the bank type",
        issued_money_omits_the_bank_type,
        "bank",
        "issuer",
    ),
    (
        "neither issued_money nor accounting lists the bank type",
        both_omit_the_bank_type,
        "bank",
        "issuer",
    ),
    (
        "accounting and issued_money list different issuers",
        accounting_omits_the_state_issuer,
        "bank",
        "issuer",
    ),
    (
        "the bank's issued is not 0 before capitalising",
        the_bank_is_listed_first,
        "bank",
        "issued",
    ),
];

#[test]
fn the_world_starts_and_each_wrong_world_is_refused_naming_the_problem() {
    assert!(Model::start(bank_world(), &catalogue()).is_ok());
    let mut wrong = vec![];
    for (case, change, refuser, word) in REFUSED {
        let mut manifest = bank_world();
        change(&mut manifest);
        let (module, said) = match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => (module, reason),
            Err(ManifestError::MissingParameter { module, parameter }) => (module, parameter),
            other => {
                wrong.push(format!(
                    "{case}: expected an install refusal, got {:?}",
                    other.err()
                ));
                continue;
            }
        };
        if module != *refuser || !said.contains(word) {
            wrong.push(format!(
                "{case}: {module}: {said:?}, wanted {refuser} naming {word:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
