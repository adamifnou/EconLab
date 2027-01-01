//! The module `bank`: capitalisation at install, and later the loans it makes.

use econlab_kernel::Value;
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::bank::bank_world;
use common::number;

#[test]
fn the_owner_pays_in_the_capital_at_install_destroying_its_deposit() {
    let mut model = Model::start(bank_world(), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (c, h, lender) = (ids[0], ids[1], ids[2]);
    // H held 5,000 and pays in the 2,000 of `bank_parameters`.
    assert_eq!(number(model.world(), h, "money"), 3000);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000);
    assert_eq!(number(model.world(), lender, "issued"), 0);

    let events = model.take_events();
    let capitalised: Vec<_> = events
        .iter()
        .filter(|event| event.info.kind == "capitalise")
        .collect();
    assert_eq!(capitalised.len(), 1);
    assert_eq!(capitalised[0].info.tick, 0);

    // Accounting names the bank: deposits 3,000 are H's money and the lender's liability, and
    // reserves are C's issued less destroyed, held by the lender.
    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(row.total, 0, "{name}");
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    assert_eq!(cell("money", h), Some(3000));
    assert_eq!(cell("money", lender), Some(-3000));
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(cell("reserves", c), Some(-5000));
    // Equity 2,000: deposits 3,000 = reserves 5,000 + loans 0 - equity 2,000.
    let (deposits, reserves, loans, equity) = (3000, 5000, 0, sheet.net_worth(lender));
    assert_eq!(equity, 2000);
    assert_eq!(deposits, reserves + loans - equity);
}

#[test]
fn a_firm_short_of_cash_borrows_and_the_loan_creates_money() {
    // F holds 0 and wants hiring 10 x per 100 = 1,000. Servicing is monthly, so it does not fire
    // on day 1.
    let mut manifest = bank_world();
    let firm = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap();
    firm.values
        .push(("hiring".to_string(), Value::Integer(10).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender, firm) = (ids[1], ids[2], ids[3]);
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let events = model.take_events();
    assert_eq!(events.iter().filter(|e| e.info.kind == "lend").count(), 1);

    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    let loan = |name: &str| model.world().property(loans[0], name).unwrap();
    assert_eq!(loan("creditor"), Value::Reference(lender));
    assert_eq!(loan("debtor"), Value::Reference(firm));
    assert_eq!(loan("principal"), Value::Integer(1000));
    assert_eq!(loan("rate_bp"), Value::Integer(1200));
    assert_eq!(loan("accrued_since"), Value::Integer(1));
    assert_eq!(loan("remainder"), Value::Integer(0));
    assert_eq!(loan("arrears"), Value::Integer(0));
    assert_eq!(number(model.world(), firm, "money"), 1000);
    assert_eq!(number(model.world(), lender, "issued"), 1000);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000);

    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(row.total, 0, "{name}");
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    assert_eq!(cell("claims", lender), Some(1000));
    assert_eq!(cell("claims", firm), Some(-1000));
    // Deposits (H 3,000 and F 1,000) = reserves + loans - equity, and the supply is up 1,000.
    assert_eq!(cell("money", h), Some(3000));
    assert_eq!(cell("money", firm), Some(1000));
    assert_eq!(cell("money", lender), Some(-4000));
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(sheet.net_worth(lender), 2000);
    assert_eq!(4000, 5000 + 1000 - 2000);
}
