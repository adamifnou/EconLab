//! `issued_money`'s supply invariant over a second issuer: a type that also declares both totals.

use std::cell::RefCell;

use econlab_kernel::{EntityId, Transaction, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Model};

mod common;
use common::{Installed, bank_type, daily, holders, module, number, policy, world_of};

/// Entities in id order: the bank, the holder and the second issuer.
const HOLDER: usize = 1;
const LENDER: usize = 2;

type Row = fn(&mut Transaction<'_>, &[EntityId]) -> Installed;

thread_local! {
    static CHOSEN: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
}

fn add(tx: &mut Transaction<'_>, id: EntityId, name: &str, by: i64) -> Installed {
    let now = match tx.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    };
    tx.set_property(id, name, Value::Integer(now + by))?;
    Ok(())
}

fn lender_issues_1000(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[HOLDER], "money", 1000)?;
    add(tx, e[LENDER], "issued", 1000)
}

fn money_up_1000_no_total(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[HOLDER], "money", 1000)
}

fn lender_total_falls(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[HOLDER], "money", -5)?;
    add(tx, e[LENDER], "issued", -5)
}

/// From day 2, one chosen transaction a day, as a test-only rule would.
fn probe() -> econlab_model::Module {
    module("probe", vec![], vec![], vec![], |setup| {
        let rows = CHOSEN.with(|rows| rows.borrow().clone());
        setup.add_process(daily("go", "settlement", move |tick| {
            let day = tick.number() as usize;
            if let Some(row) = day.checked_sub(2).and_then(|at| rows.get(at)) {
                let ids: Vec<EntityId> = tick.entity_ids().collect();
                let mut tx = tick.begin("go", None, &[], &[])?;
                row(&mut tx, &ids)?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// A bank, a holder with 10 and a lender (type `lender`, both totals at 0), all active from day 0;
/// `issuer` names the issuing types. Runs day 1, then one row a day from day 2 and returns each
/// day's result.
fn run(issuer: &str, rows: &[Row]) -> (Model, Vec<Result<u64, econlab_kernel::StepError>>) {
    CHOSEN.with(|chosen| *chosen.borrow_mut() = rows.to_vec());
    let mut modules = catalogue();
    modules.push(probe());
    let mut parameters = policy("household", 0, "day");
    for (name, value) in &mut parameters {
        if name == "issuer" {
            *value = Value::String(issuer.to_string());
        }
    }
    let mut manifest = world_of(vec![holders("household", 1, 10)], parameters);
    let mut lender = bank_type();
    lender.name = "lender".to_string();
    manifest.entity_types.push(lender);
    manifest.initial.push(EntityGroup {
        entity_type: "lender".to_string(),
        count: 1,
        values: vec![
            ("issued".to_string(), Value::Integer(0).into()),
            ("destroyed".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    manifest.modules.push(common::uses("probe"));
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step(), Ok(1));
    let results = rows.iter().map(|_| model.step()).collect();
    (model, results)
}

/// The refusal is the supply invariant's, not some other error.
fn assert_invariant_refusal(result: &Result<u64, econlab_kernel::StepError>) {
    let error = result.as_ref().unwrap_err().to_string();
    assert!(error.contains("supply"), "{error}");
}

#[test]
fn a_named_second_issuers_total_may_record_money_created_for_a_holder() {
    let (model, results) = run("bank,lender", &[lender_issues_1000]);
    assert_eq!(results, [Ok(2)]);
    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    assert_eq!(number(model.world(), ids[HOLDER], "money"), 1010);
    assert_eq!(number(model.world(), ids[LENDER], "issued"), 1000);
}

#[test]
fn money_rising_with_no_total_moving_is_refused() {
    let (_, results) = run("bank,lender", &[money_up_1000_no_total]);
    assert_invariant_refusal(&results[0]);
}

/// Day 2 legitimately raises the lender's `issued` to 1,000; day 3 lowers it by 5 with the
/// holder's money, so only the no-fall rule can refuse it.
#[test]
fn a_named_second_issuers_total_falling_is_refused() {
    let (_, results) = run("bank,lender", &[lender_issues_1000, lender_total_falls]);
    assert_eq!(results[0], Ok(2));
    assert_invariant_refusal(&results[1]);
}

#[test]
fn a_type_not_named_as_issuer_cannot_create_money() {
    let (_, results) = run("bank", &[lender_issues_1000]);
    assert_invariant_refusal(&results[0]);
}
