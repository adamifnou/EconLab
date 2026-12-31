//! The module `accounting`: balance sheets and the checks that keep them honest.

use econlab_kernel::Value;
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Manifest, Model};

mod common;
use common::{ALL_CATEGORIES, holders, holder_type, uses};

/// `fixed_money` then `accounting` over `household` holders of `money`, no issuer, claim or
/// capital; the check runs in the manifest's last phase.
fn fixed_money_world(balances: &[i64]) -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let base = village();
    let mut money = uses("fixed_money");
    money.parameters = vec![("property".to_string(), text("money"))];
    let mut accounting = uses("accounting");
    accounting.parameters = vec![
        ("property".to_string(), text("money")),
        ("holder".to_string(), text("household")),
        ("issuer".to_string(), Value::Null),
        ("claim".to_string(), Value::Null),
        ("capital".to_string(), Value::Null),
        ("phase".to_string(), text(base.phases.last().unwrap())),
    ];
    let used: Vec<_> = catalogue()
        .into_iter()
        .filter(|m| m.id == "fixed_money" || m.id == "accounting")
        .flat_map(|m| m.categories)
        .collect();
    Manifest {
        modules: vec![money, accounting],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| !used.contains(category))
            .collect(),
        entity_types: vec![holder_type("household")],
        resources: vec![],
        initial: balances.iter().map(|m| holders("household", 1, *m)).collect(),
        ..base
    }
}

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
