//! The module `bank`: capitalisation at install, and later the loans it makes.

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

    // Bank equity is 2,000, shown as the lender's +2,000 in the money row.
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    let cell = |id| money.cells.iter().find(|(who, _)| *who == id).map(|c| c.1);
    assert_eq!(cell(h), Some(3000));
    assert_eq!(cell(c), Some(-5000));
    assert_eq!(cell(lender), Some(2000));
    assert_eq!(money.total, 0);
    // Deposits 3,000 = reserves 5,000 + loans 0 - equity 2,000.
    let (deposits, reserves, loans, equity) = (3000, 5000, 0, 2000);
    assert_eq!(cell(h), Some(deposits));
    assert_eq!(-cell(c).unwrap(), reserves);
    assert_eq!(cell(lender), Some(equity));
    assert_eq!(deposits, reserves + loans - equity);
}
