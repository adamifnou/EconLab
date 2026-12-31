//! The module `accounting`: balance sheets and the checks that keep them honest.

use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::accounting::fixed_money_world;

#[test]
fn money_row_sums_each_holder_and_the_economy_is_their_total() {
    assert!(catalogue().iter().any(|m| m.id == "accounting"));
    let model = Model::start(fixed_money_world(&[1500, 200]), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    assert_eq!(money.total, 1700);
    assert_eq!(money.cells, [(ids[0], 1500), (ids[1], 200)]);
    assert_eq!(sheet.net_worth(ids[0]), 1500);
    assert_eq!(sheet.net_worth(ids[1]), 200);
    assert_eq!(sheet.economy(), 1700);
}
