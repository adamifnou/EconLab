//! Ticket 123: `bank` with a `collateral` resource installs only with the parameters it needs.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::bank::{collateral_world, firm_holds, firm_wants, workers_asking};
use common::number;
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

/// Ends the fourth worker (entity 7) on day 1, before the bank lends in `planning`.
fn end_worker() -> econlab_model::Module {
    common::module("end_worker", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("end_worker", "demographics", |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let worker = tick.entity_ids().nth(7).unwrap();
            let mut tx = tick.begin("end_worker", None, &[], &[])?;
            tx.set_status(worker, econlab_kernel::Status::Ended)?;
            common::finish(tx)
        }));
        Ok(())
    })
}

/// F holds 10 `capital` and 0 money and wants 15,000 (hiring 150 x per 100). Workers ask 60, 75,
/// 90 and 50, and the last is ended on day 1. Returns F's money, the principal and `pledged` of
/// its claim after day 1.
fn day_one(collateral: bool) -> (i64, i64, i64) {
    let mut manifest = collateral_world();
    if !collateral {
        let bank = manifest.modules.iter_mut().find(|m| m.id == "bank").unwrap();
        bank.parameters.retain(|(name, _)| {
            !["collateral", "ltv_bp", "worker", "wage", "labour_per_capital"].contains(&name.as_str())
        });
    }
    firm_wants(&mut manifest, 0, 150);
    firm_holds(&mut manifest, "capital", 10);
    workers_asking(&mut manifest, &[60, 75, 90, 50]);
    manifest.modules.push(common::uses("end_worker"));
    let mut modules = catalogue();
    modules.push(end_worker());
    let mut model = Model::start(manifest, &modules).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    assert_eq!(model.step(), Ok(1));
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    (
        number(model.world(), firm, "money"),
        number(model.world(), loans[0], "principal"),
        number(model.world(), loans[0], "pledged"),
    )
}

#[test]
fn the_loan_to_value_limit_caps_the_draw_and_pledges_the_units() {
    // Control: without collateral the bank (capital 2,000 at 800 bp, room 25,000) lends all
    // 15,000, so the capital requirement does not bind; any cut below is the collateral limit.
    assert_eq!(day_one(false), (15_000, 15_000, 0));

    // v = 40 x 60 = 2,400 (the ended worker's 50 is ignored); limit = 10 x 2,400 x 5,000 /
    // 10,000 = 12,000; pledged = ceil(12,000 x 10,000 / (2,400 x 5,000)) = 10.
    assert_eq!(day_one(true), (12_000, 12_000, 10));
}
