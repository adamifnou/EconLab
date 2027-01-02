//! Ticket 110: a business that closes owing its creditor pays it first, and what it cannot pay
//! is written off.

use econlab_kernel::{Change, Status, Value};
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, GroupValue, Manifest, Model, Spread};

mod common;
use common::bank::{business_over_the_bank, firm_wants};
use common::{everyones_money, number};

/// Entities in id order: state issuer C 0, household H 1 (the heir), bank B 2, firm F 3, state 4.
const BANK: usize = 2;
const FIRM: usize = 3;

fn set_business(manifest: &mut Manifest, name: &str, value: Value) {
    let business = manifest.modules.iter_mut().find(|m| m.id == "business");
    business.unwrap().parameters.push((name.to_string(), value));
}

/// F (no money, no capital) owes B `principal` from a claim built by hand (entity 5), with no
/// arrears. The bank's `issued` must start at 0, so the claim is an asset with no issue behind
/// it: B's equity starts at `principal`, and only its fall is tested. `business` has `claim` set
/// to "loan" when `resolving`.
fn debtor_with_no_money(principal: i64, resolving: bool) -> Model {
    debtor(principal, 0, 0, &[], resolving)
}

/// As above, with `arrears`, `pledged` units and the stocks F holds.
fn debtor(
    principal: i64,
    arrears: i64,
    pledged: i64,
    stocks: &[(&str, i64)],
    resolving: bool,
) -> Model {
    let manifest = debtor_manifest(principal, arrears, pledged, stocks, resolving);
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    Model::start(manifest, &modules).unwrap()
}

fn debtor_manifest(
    principal: i64,
    arrears: i64,
    pledged: i64,
    stocks: &[(&str, i64)],
    resolving: bool,
) -> Manifest {
    let mut manifest = business_over_the_bank(1);
    firm_wants(&mut manifest, 0, 0);
    for (resource, units) in stocks {
        common::bank::firm_holds(&mut manifest, resource, *units);
    }
    if resolving {
        set_business(&mut manifest, "claim", Value::String("loan".to_string()));
    }
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    let zero = |name: &str| (name.to_string(), Value::Integer(0).into());
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", BANK as u64)),
            ("debtor".to_string(), spread("firm", FIRM as u64)),
            ("principal".to_string(), Value::Integer(principal).into()),
            ("rate_bp".to_string(), Value::Integer(500).into()),
            zero("accrued_since"),
            zero("remainder"),
            ("arrears".to_string(), Value::Integer(arrears).into()),
            ("pledged".to_string(), Value::Integer(pledged).into()),
        ],
        stocks: vec![],
    });
    manifest
}

#[test]
fn a_current_debtor_with_no_money_closes_and_its_principal_is_written_off() {
    // D: arrears 0, principal 1,000, money 0; `close_below` 1 closes F on day 1.
    let mut model = debtor_with_no_money(1_000, true);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (bank, firm, claim) = (ids[BANK], ids[FIRM], ids[5]);
    let equity = |model: &Model| balance_sheet(model).unwrap().net_worth(bank);
    let (equity_before, money_before) = (equity(&model), everyones_money(model.world()));
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let world = model.world();
    for name in ["principal", "arrears", "remainder"] {
        assert_eq!(number(world, claim, name), 0, "{name}");
    }
    assert_eq!(world.status(claim), Ok(Status::Ended), "the claim ends");
    assert_eq!(world.status(firm), Ok(Status::Ended), "the firm ends");
    assert_eq!(equity(&model), equity_before - 1_000);
    assert_eq!(everyones_money(model.world()), money_before);
    let kinds: Vec<_> = model
        .take_events()
        .into_iter()
        .map(|e| e.info.kind)
        .collect();
    assert!(kinds.iter().any(|k| k == "write_off"), "{kinds:?}");
}

#[test]
fn with_nothing_sold_the_bank_gets_nothing_and_goods_go_to_the_state_not_the_heir() {
    // C and the C part of F: no `liquidation`. F owes 2,000 and arrears 37 (a servicing it could
    // not pay), pledges 2 of its 3 units, holds 4 bread and 0 money, and closes on day 1. The
    // claim is built by hand: a real borrow needs F to spend the loan, and a real servicing
    // needs 30 ticks with F alive, and no module in this world drains F's money.
    let stocks = [("capital", 3), ("bread", 4)];
    let mut model = debtor(2_000, 37, 2, &stocks, true);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (bank, firm, heir, state, claim) = (ids[BANK], ids[FIRM], ids[1], ids[4], ids[5]);
    let equity = |model: &Model| balance_sheet(model).unwrap().net_worth(bank);
    let held = |model: &Model, id, what: &str| model.world().stock(id, what).unwrap();
    let (equity_before, money_before) = (equity(&model), everyones_money(model.world()));
    let heir_before = (
        number(model.world(), heir, "money"),
        held(&model, heir, "bread"),
        held(&model, heir, "labour"),
        held(&model, heir, "capital"),
    );
    let destroyed_before = number(model.world(), bank, "destroyed");
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let world = model.world();
    assert_eq!(
        number(world, bank, "destroyed"),
        destroyed_before,
        "the bank gets 0"
    );
    for name in ["principal", "arrears", "remainder"] {
        assert_eq!(number(world, claim, name), 0, "{name}");
    }
    assert_eq!(world.status(claim), Ok(Status::Ended));
    assert_eq!(world.status(firm), Ok(Status::Ended));
    assert_eq!(equity(&model), equity_before - 2_000);
    assert_eq!(everyones_money(model.world()), money_before);
    assert_eq!(held(&model, state, "capital"), 3);
    assert_eq!(held(&model, state, "bread"), 4);
    assert_eq!(held(&model, state, "labour"), 0);
    let heir_after = (
        number(model.world(), heir, "money"),
        held(&model, heir, "bread"),
        held(&model, heir, "labour"),
        held(&model, heir, "capital"),
    );
    assert_eq!(
        heir_after, heir_before,
        "strict priority: the heir gets nothing"
    );
    let kinds: Vec<_> = model
        .take_events()
        .into_iter()
        .map(|e| e.info.kind)
        .collect();
    assert!(kinds.iter().any(|k| k == "write_off"), "{kinds:?}");
}

/// Gives the first worker (entity 6) one hour of labour each day, so `business` has a price.
fn offer_labour() -> econlab_model::Module {
    common::module("offer_labour", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("offer_labour", "demographics", |tick| {
            let worker = tick.entity_ids().nth(6).unwrap();
            let mut tx = tick.begin("offer_labour", None, &[], &[])?;
            tx.add(worker, "labour", 1)?;
            common::finish(tx)
        }));
        Ok(())
    })
}

#[test]
fn a_sale_pays_the_firm_the_lien_follows_the_units_and_the_shortfall_is_written_off() {
    // B: F owes 12,000, pledges 10 units and holds 6 (as if wear had taken 4; the claim is built
    // by hand, since wear is random and a removal stub adds a module for no gain). F has 0 money
    // and 4 bread. Workers (ids 6 to 8) ask 60, 75 and 90, and worker 6 holds labour, so a unit
    // sells at 50 x 40 x 60 / 100 = 1,200. Six buyers (ids 9 to 14) each want 1 unit.
    let mut manifest = debtor_manifest(12_000, 0, 10, &[("capital", 6), ("bread", 4)], true);
    common::bank::workers_asking(&mut manifest, &[60, 75, 90]);
    for _ in 0..6 {
        let mut buyer = common::holders("firm", 1, 1_000_000);
        buyer
            .values
            .push(("hiring".to_string(), Value::Integer(0).into()));
        buyer.stocks.push(("capital".to_string(), 10));
        manifest.initial.push(buyer);
    }
    let business = manifest.modules.iter_mut().find(|m| m.id == "business");
    business.unwrap().parameters.extend([
        ("liquidation".to_string(), Value::Integer(50)),
        ("worker".to_string(), Value::String("worker".to_string())),
        ("wage".to_string(), Value::String("wage".to_string())),
    ]);
    manifest.modules.push(common::uses("offer_labour"));
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    modules.push(offer_labour());
    let mut model = Model::start(manifest, &modules).unwrap();

    let ids: Vec<_> = model.world().entity_ids().collect();
    let (bank, firm, heir, state, claim) = (ids[BANK], ids[FIRM], ids[1], ids[4], ids[5]);
    let buyers = &ids[9..15];
    let equity = |model: &Model| balance_sheet(model).unwrap().net_worth(bank);
    let held = |model: &Model, id, what: &str| model.world().stock(id, what).unwrap();
    let heir_of = |model: &Model| {
        let world = model.world();
        let money = number(world, heir, "money");
        (
            money,
            held(model, heir, "bread"),
            held(model, heir, "labour"),
        )
    };
    let (equity_before, money_before) = (equity(&model), everyones_money(model.world()));
    let (heir_before, destroyed_before) =
        (heir_of(&model), number(model.world(), bank, "destroyed"));
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the lien must not stop the sale");

    // Each sale sets `pledged` to the units F holds after it: 5, 4, 3, 2, 1, 0.
    let mut pledged = vec![];
    for event in model
        .take_events()
        .iter()
        .filter(|e| e.info.kind == "liquidate")
    {
        for change in &event.changes {
            if let Change::Property {
                entity,
                name,
                after: Value::Integer(n),
                ..
            } = change
            {
                if *entity == claim && name == "pledged" {
                    pledged.push(*n);
                }
            }
        }
    }
    assert_eq!(pledged, vec![5, 4, 3, 2, 1, 0]);

    let world = model.world();
    assert_eq!(number(world, bank, "destroyed"), destroyed_before + 7_200);
    for name in ["principal", "arrears", "remainder", "pledged"] {
        assert_eq!(number(world, claim, name), 0, "{name}");
    }
    assert_eq!(world.status(claim), Ok(Status::Ended));
    assert_eq!(world.status(firm), Ok(Status::Ended));
    assert_eq!(equity(&model), equity_before - 4_800);
    let after: i64 = everyones_money(model.world()).iter().sum();
    assert_eq!(after, money_before.iter().sum::<i64>() - 7_200);
    assert_eq!(
        heir_of(&model),
        heir_before,
        "strict priority: the heir gets nothing"
    );
    assert_eq!(held(&model, state, "bread"), 4);
    assert_eq!(held(&model, state, "labour"), 0);
    assert_eq!(held(&model, state, "capital"), 0);
    for buyer in buyers {
        assert_eq!(held(&model, *buyer, "capital"), 11);
    }
    assert_eq!(held(&model, firm, "capital"), 0);
}
