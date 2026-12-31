//! The module `double_auction`: a trader created after install trades (ticket 76).

use econlab_kernel::{Status, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Model, Module, Setup};

mod common;
use common::double_auction::{buyers, manifest};
use common::{Installed, daily, finish, module, of_type, uses};

fn install_newcomer(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("newcomer", "demographics", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("newcomer", None, &[], &[])?;
            let seller = tx.create_entity(
                "seller",
                &[("limits", Value::String("50".to_string()))],
            )?;
            tx.set_status(seller, Status::Active)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// A module that creates one seller with a single unit of cost 50 on day 2.
fn newcomer() -> Module {
    module("newcomer", vec![], vec![], vec![], install_newcomer)
}

fn number(model: &Model, id: econlab_kernel::EntityId, name: &str) -> i64 {
    match model.world().property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_seller_created_after_install_with_valid_limits_trades_from_the_next_period() {
    // Only a buyer (value 150) at the start: with no seller, nothing can trade. The newcomer
    // (cost 50) is created on day 2 before allocation, so it trades on days 2 and 3, each at 100:
    // surplus is 50 each period (it resets) and money accumulates.
    let mut manifest = manifest(&[buyers(1, "150", 1000)], "zi_unconstrained", 100, 100);
    manifest.modules.insert(0, uses("newcomer"));
    let mut modules = catalogue();
    modules.push(newcomer());
    let mut model = Model::start(manifest, &modules).expect("starts");
    assert!(of_type(model.world(), "seller").is_empty());

    let (_, error) = model.step_days(1);
    assert_eq!(error, None);
    assert!(of_type(model.world(), "seller").is_empty());
    let buyer = of_type(model.world(), "buyer")[0];
    assert_eq!(number(&model, buyer, "money"), 1000);
    let (_, error) = model.step_days(2);
    assert_eq!(error, None);

    let sellers = of_type(model.world(), "seller");
    assert_eq!(sellers.len(), 1);
    let seller = sellers[0];
    assert_eq!(model.world().status(seller), Ok(Status::Active));
    assert_eq!(number(&model, seller, "surplus"), 50, "the newcomer's surplus");
    assert_eq!(number(&model, seller, "money"), 200, "the newcomer's money");
    assert_eq!(number(&model, buyer, "surplus"), 50, "the buyer's surplus");
    assert_eq!(number(&model, buyer, "money"), 800, "the buyer's money");
}
