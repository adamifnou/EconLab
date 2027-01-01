//! `accounting` over several issuers: the money row takes each one's issued less destroyed.

use econlab_kernel::Value;
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::bank::bank_world;
use common::{daily, module, uses};

/// On day 1 the lender (third entity) issues 1,000 to the firm (fourth), in one transaction.
fn issue() -> econlab_model::Module {
    module("issue", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("issue", "settlement", |tick| {
            if tick.number() == 1 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let mut tx = tick.begin("issue", None, &[], &[])?;
                tx.set_property(ids[3], "money", Value::Integer(1000))?;
                tx.set_property(ids[2], "issued", Value::Integer(1000))?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn the_money_row_takes_every_named_issuers_total() {
    // The world of `bank_world` without the `bank` module: C issued 5,000 for H's 5,000.
    let mut manifest = bank_world();
    manifest.modules.retain(|used| used.id != "bank");
    manifest.modules.push(uses("issue"));
    let mut modules = catalogue();
    modules.push(issue());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (c, h, lender, firm) = (ids[0], ids[1], ids[2], ids[3]);
    // The step's tick-end check must pass.
    assert_eq!(model.step(), Ok(1));
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    let cell = |id| money.cells.iter().find(|(who, _)| *who == id).map(|c| c.1);
    assert_eq!(cell(c), Some(-5000));
    assert_eq!(cell(lender), Some(-1000));
    assert_eq!(cell(h), Some(5000));
    assert_eq!(cell(firm), Some(1000));
    assert_eq!(money.total, 0);
    assert!(!money.exempt);
}
