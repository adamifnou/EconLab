//! `issued_money`'s supply invariant over a second issuer: a type that also declares both totals.

use std::cell::Cell;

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
    static CHOSEN: Cell<Option<Row>> = const { Cell::new(None) };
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

/// On day 2 runs the chosen transaction, as a test-only rule would.
fn probe() -> econlab_model::Module {
    module("probe", vec![], vec![], vec![], |setup| {
        let row = CHOSEN.get().unwrap();
        setup.add_process(daily("go", "settlement", move |tick| {
            if tick.number() == 2 {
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

/// A bank, a holder with 10 and a second issuer (type `lender`) whose `issued` starts at 5.
/// Returns the model after day 1 and the result of day 2.
fn run(row: Row) -> (Model, Result<u64, econlab_kernel::StepError>) {
    CHOSEN.set(Some(row));
    let mut modules = catalogue();
    modules.push(probe());
    let mut manifest = world_of(vec![holders("household", 1, 10)], policy("household", 0, "day"));
    let mut lender = bank_type();
    lender.name = "lender".to_string();
    manifest.entity_types.push(lender);
    manifest.initial.push(EntityGroup {
        entity_type: "lender".to_string(),
        count: 1,
        values: vec![
            ("issued".to_string(), Value::Integer(5).into()),
            ("destroyed".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    manifest.modules.push(common::uses("probe"));
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step(), Ok(1));
    let result = model.step();
    (model, result)
}

#[test]
fn a_second_issuers_total_may_record_money_created_for_a_holder() {
    let (model, result) = run(lender_issues_1000);
    assert_eq!(result, Ok(2));
    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    assert_eq!(number(model.world(), ids[HOLDER], "money"), 1010);
    assert_eq!(number(model.world(), ids[LENDER], "issued"), 1005);
}

#[test]
fn money_rising_with_no_total_moving_is_refused() {
    let (_, result) = run(money_up_1000_no_total);
    assert!(result.is_err());
}

#[test]
fn a_second_issuers_total_falling_is_refused() {
    let (_, result) = run(lender_total_falls);
    assert!(result.is_err());
}
