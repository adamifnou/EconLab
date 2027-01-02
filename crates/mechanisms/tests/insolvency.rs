//! Ticket 110: a business that closes owing its creditor pays it first, and what it cannot pay
//! is written off.

use econlab_kernel::{Change, Status, Value};
use econlab_mechanisms::accounting::{balance_sheet, flows};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, GroupValue, Manifest, Model, Spread};

mod common;
use common::bank::{business_over_the_bank, firm_wants};
use common::{everyones_money, number};

/// Entities in id order: state issuer C 0, household H 1 (the heir), bank B 2, firm F 3, state 4.
const BANK: usize = 2;
const FIRM: usize = 3;

/// F starts with `money` and hiring 0. `firm_wants` replaces F's values, so F's `owner` (the
/// heir H) is put back; without it F has no heir and everything goes to the recipient.
fn firm_with_money(manifest: &mut Manifest, money: i64) {
    firm_wants(manifest, money, 0);
    let firm = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "firm");
    firm.unwrap().values.push((
        "owner".to_string(),
        GroupValue::Spread(Spread {
            entity_type: "household".to_string(),
            first: 1,
            over: 1,
        }),
    ));
}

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
    firm_with_money(&mut manifest, 0);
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

/// `debtor_manifest` with `liquidation` 50, workers asking 60, 75 and 90 (ids 6 to 8, worker 6
/// holding labour), and six buyers (ids 9 to 14) each wanting 1 unit at 1,200. F holds `money`.
fn selling_debtor(
    principal: i64,
    arrears: i64,
    pledged: i64,
    money: i64,
    close_below: i64,
    stocks: &[(&str, i64)],
) -> Model {
    let manifest = selling_manifest(principal, arrears, pledged, money, close_below, stocks);
    start_selling(manifest)
}

fn start_selling(manifest: Manifest) -> Model {
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    modules.push(offer_labour());
    Model::start(manifest, &modules).unwrap()
}

fn selling_manifest(
    principal: i64,
    arrears: i64,
    pledged: i64,
    money: i64,
    close_below: i64,
    stocks: &[(&str, i64)],
) -> Manifest {
    let mut manifest = debtor_manifest(principal, arrears, pledged, stocks, true);
    firm_with_money(&mut manifest, money);
    common::set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(close_below),
    );
    // `per` 0 means F's hiring wants no money, so the bank never tops its loan up on day 1.
    common::set_parameter(&mut manifest, "bank", "per", Value::Integer(0));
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
    manifest
}

#[test]
fn a_sale_pays_the_firm_the_lien_follows_the_units_and_the_shortfall_is_written_off() {
    // B: F owes 12,000, pledges 10 units and holds 6 (as if wear had taken 4; the claim is built
    // by hand, since wear is random and a removal stub adds a module for no gain). F has 0 money
    // and 4 bread. Workers (ids 6 to 8) ask 60, 75 and 90, and worker 6 holds labour, so a unit
    // sells at 50 x 40 x 60 / 100 = 1,200. Six buyers (ids 9 to 14) each want 1 unit.
    let mut model = selling_debtor(12_000, 0, 10, 0, 1, &[("capital", 6), ("bread", 4)]);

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
                && *entity == claim
                && name == "pledged"
            {
                pledged.push(*n);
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

#[test]
fn a_sale_that_covers_the_debt_pays_the_creditor_and_the_surplus_goes_to_the_heir() {
    // A: F owes 5,000 (pledged 5, no arrears), holds 6 units, 4 bread and 3,000 money, and
    // closes (its money is below 4,000). Six sales at 1,200 pay F 7,200, so it holds 10,200: the
    // bank destroys 5,000 and the heir gets the other 5,200 and F's bread.
    let stocks = [("capital", 6), ("bread", 4)];
    let mut model = selling_debtor(5_000, 0, 5, 3_000, 4_000, &stocks);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (bank, firm, heir, state, claim) = (ids[BANK], ids[FIRM], ids[1], ids[4], ids[5]);
    let buyers = &ids[9..15];
    let equity = |model: &Model| balance_sheet(model).unwrap().net_worth(bank);
    let held = |model: &Model, id, what: &str| model.world().stock(id, what).unwrap();
    let sum = |model: &Model| everyones_money(model.world()).iter().sum::<i64>();
    let (equity_before, money_before) = (equity(&model), sum(&model));
    let heir_money = number(model.world(), heir, "money");
    let destroyed_before = number(model.world(), bank, "destroyed");
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let world = model.world();
    assert_eq!(number(world, bank, "destroyed"), destroyed_before + 5_000);
    assert_eq!(number(world, heir, "money"), heir_money + 5_200);
    assert_eq!(held(&model, heir, "bread"), 4);
    for name in ["principal", "arrears", "remainder", "pledged"] {
        assert_eq!(number(world, claim, name), 0, "{name}");
    }
    assert_eq!(world.status(claim), Ok(Status::Ended));
    assert_eq!(world.status(firm), Ok(Status::Ended));
    assert_eq!(equity(&model), equity_before);
    assert_eq!(sum(&model), money_before - 5_000);
    assert_eq!(held(&model, firm, "capital"), 0);
    assert_eq!(held(&model, state, "capital"), 0);
    for buyer in buyers {
        assert_eq!(held(&model, *buyer, "capital"), 11);
    }
}

#[test]
fn the_firms_money_pays_arrears_before_principal() {
    // F (money 300, below 1,000) owes principal 1,000 and arrears 200, with nothing to sell. The
    // 300 is destroyed: 200 of arrears first, then 100 of principal, and 900 is written off.
    let mut manifest = debtor_manifest(1_000, 200, 0, &[], true);
    firm_with_money(&mut manifest, 300);
    common::set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(1_000),
    );
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    let mut model = Model::start(manifest, &modules).unwrap();
    let claim = model.world().entity_ids().nth(5).unwrap();
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let mut seen = vec![];
    for event in model
        .take_events()
        .iter()
        .filter(|e| e.info.kind == "resolve")
    {
        for change in &event.changes {
            if let Change::Property {
                entity,
                name,
                after: Value::Integer(n),
                ..
            } = change
                && *entity == claim
            {
                seen.push((name.clone(), *n));
            }
        }
    }
    seen.sort();
    assert_eq!(
        seen,
        vec![("arrears".to_string(), 0), ("principal".to_string(), 900)]
    );
}

#[test]
fn a_closing_debtor_with_two_creditors_stops_the_run_naming_both_claims() {
    // E: F (0 money, closes on day 1) owes the bank B 1,000 and the household H 500, the second
    // by a hand-built claim of the same type that moved no money.
    let mut manifest = debtor_manifest(1_000, 0, 0, &[], true);
    firm_with_money(&mut manifest, 0);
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
            ("creditor".to_string(), spread("household", 1)),
            ("debtor".to_string(), spread("firm", FIRM as u64)),
            ("principal".to_string(), Value::Integer(500).into()),
            ("rate_bp".to_string(), Value::Integer(500).into()),
            zero("accrued_since"),
            zero("remainder"),
            zero("arrears"),
            zero("pledged"),
        ],
        stocks: vec![],
    });
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, banks, homes) = (ids[FIRM], ids[5], ids[6]);

    let error = model.step().unwrap_err();

    let told = format!("{error:?}");
    assert!(
        matches!(error, econlab_kernel::StepError::Process { tick: 1, .. })
            && told.contains(&format!("{banks:?}"))
            && told.contains(&format!("{homes:?}")),
        "{told}"
    );
    // Nothing was paid or written off for either claim.
    let world = model.world();
    assert_eq!(number(world, banks, "principal"), 1_000);
    assert_eq!(number(world, homes, "principal"), 500);
    assert_eq!(world.status(banks), Ok(Status::Active));
    assert_eq!(world.status(homes), Ok(Status::Active));
    assert_eq!(world.status(firm), Ok(Status::Active));
}

/// Gives worker 8 (the first) one hour of labour each day, and from day 150 lowers its wage to
/// 30 (a wage fall: units are worth half as much to the bank and to buyers).
fn labour_and_wage_fall() -> econlab_model::Module {
    common::module("labour_and_wage_fall", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily(
            "labour_and_wage_fall",
            "demographics",
            |tick| {
                let worker = tick.entity_ids().nth(8).unwrap();
                let now = tick.number();
                let mut tx = tick.begin("labour_and_wage_fall", None, &[], &[])?;
                tx.add(worker, "labour", 1)?;
                if now == 150 {
                    tx.set_property(worker, "wage", Value::Integer(30))?;
                }
                common::finish(tx)
            },
        ));
        Ok(())
    })
}

/// Leaves a firm with less money by handing it to H: firm 0 is emptied on day 10 (closes current),
/// firm 1 is left 50 on day 29 (misses its servicing, falls into arrears) and emptied on day 40,
/// firm 2 is emptied on day 200 (after the wage fall). Firm 3 is drained on day 320, when the buyers are no longer topped up (from day 300), so it closes with nothing sold.
fn drain() -> econlab_model::Module {
    common::module("drain", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("drain", "demographics", |tick| {
            let plan = [
                (10, 0, 10),
                (29, 1, 50),
                (40, 1, 10),
                (200, 2, 10),
                (320, 3, 10),
            ];
            let ids: Vec<_> = tick.entity_ids().collect();
            let now = tick.number();
            let active: Vec<_> = ids
                .iter()
                .map(|id| tick.status(*id) == Ok(Status::Active))
                .collect();
            let mut tx = tick.begin("drain", None, &[], &[])?;
            let money = |tx: &econlab_kernel::Transaction<'_>, id| match tx.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                other => panic!("{other:?}"),
            };
            for (day, k, keep) in plan {
                let firm = ids[3 + k];
                if now != day || !active[3 + k] {
                    continue;
                }
                let (held, heir) = (money(&tx, firm), money(&tx, ids[1]));
                let moved = (held - keep).max(0);
                tx.set_property(firm, "money", Value::Integer(held - moved))?;
                tx.set_property(ids[1], "money", Value::Integer(heir + moved))?;
            }
            // The rich buyers (ids 11, 12) are topped up from the state, which got what they paid out.
            for buyer in [ids[11], ids[12]].into_iter().filter(|_| now < 300) {
                let (pot, has) = (money(&tx, ids[7]), money(&tx, buyer));
                let given = (1_000_000 - has).clamp(0, pot);
                tx.set_property(ids[7], "money", Value::Integer(pot - given))?;
                tx.set_property(buyer, "money", Value::Integer(has + given))?;
            }
            common::finish(tx)
        }));
        Ok(())
    })
}

#[test]
fn the_books_balance_every_tick_of_a_year_with_sales_write_offs_and_a_wage_fall() {
    // Four firms (ids 3 to 6, 10 units each) borrow through the real bank; `drain` empties some
    // of them so they close under `close_below` 20: firm 0 before any servicing, firm 1 after a
    // missed one (arrears), firm 2 after the wage fall. Workers (ids 8 to 10) ask 60, 75, 90 and
    // worker 8 holds labour; two rich firms (ids 11, 12) and the surviving firms buy. Liquidation
    // is on, so the closures are sales; the wage fall halves the price. No firm holds labour, so
    // nothing is built or produced and capital and bread are conserved exactly.
    let mut manifest = debtor_manifest(1, 0, 0, &[], true);
    manifest.initial.pop();
    firm_with_money(&mut manifest, 0);
    let firms = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "firm");
    let firms = firms.unwrap();
    firms.count = 4;
    firms.stocks.push(("capital".to_string(), 10));
    common::bank::workers_asking(&mut manifest, &[60, 75, 90]);
    for _ in 0..2 {
        let mut buyer = common::holders("firm", 1, 1_000_000);
        buyer
            .values
            .push(("hiring".to_string(), Value::Integer(0).into()));
        buyer.stocks.push(("capital".to_string(), 10));
        manifest.initial.push(buyer);
    }
    common::set_parameter(&mut manifest, "business", "close_below", Value::Integer(20));
    // Nothing is repaid at a servicing (only interest is due), so F6 with its small loan keeps
    // its money and is still open on day 320.
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(0));
    let business = manifest.modules.iter_mut().find(|m| m.id == "business");
    business.unwrap().parameters.extend([
        ("liquidation".to_string(), Value::Integer(50)),
        ("worker".to_string(), Value::String("worker".to_string())),
        ("wage".to_string(), Value::String("wage".to_string())),
    ]);
    manifest.modules.push(common::uses("labour_and_wage_fall"));
    manifest.modules.push(common::uses("drain"));
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    modules.push(labour_and_wage_fall());
    modules.push(drain());
    let mut model = Model::start(manifest, &modules).unwrap();
    let total = |model: &Model, what: &str| -> i64 {
        let world = model.world();
        world
            .entity_ids()
            .map(|id| world.stock(id, what).unwrap_or(0))
            .sum()
    };
    let last_firm = model.world().entity_ids().nth(6).unwrap();
    let (capital, bread) = (total(&model, "capital"), total(&model, "bread"));
    model.take_events();

    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let (mut arrears_paid_first, mut closed_unsold) = (false, false);
    for tick in 1..=360 {
        assert_eq!(model.step(), Ok(tick), "the tick-end check passes");
        let events = model.take_events();
        assert_eq!(total(&model, "capital"), capital, "tick {tick}: capital");
        assert_eq!(total(&model, "bread"), bread, "tick {tick}: bread");
        for event in &events {
            *seen.entry(event.info.kind.clone()).or_default() += 1;
            if tick >= 300 {
                assert_ne!(event.info.kind, "liquidate", "tick {tick}: nobody can buy");
                closed_unsold |= event.info.kind == "close"
                    && event.changes.iter().any(|c| matches!(c, Change::Status { entity, after: Status::Ended, .. } if *entity == last_firm));
            }
            let (mut held, mut issued) = (0i64, 0i64);
            for change in &event.changes {
                if let Change::Property {
                    name,
                    before: Value::Integer(b),
                    after: Value::Integer(a),
                    ..
                } = change
                {
                    match name.as_str() {
                        "money" => held += a - b,
                        "issued" => issued += a - b,
                        "destroyed" => issued -= a - b,
                        _ => {}
                    }
                }
            }
            assert_eq!(
                held, issued,
                "tick {tick}: {} money vs issued",
                event.info.kind
            );
            arrears_paid_first |= event.info.kind == "resolve"
                && event.changes.iter().any(|c| matches!(c, Change::Property { name, before: Value::Integer(n), .. } if name == "arrears" && *n > 0));
        }
        for row in &flows(&model, &events).unwrap().rows {
            assert_eq!(row.total, 0, "tick {tick}: flow {}", row.name);
        }
        let sheet = balance_sheet(&model).unwrap();
        for name in ["money", "reserves", "claims"] {
            let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.total, 0, "tick {tick}: {name}");
        }
    }
    for kind in ["lend", "interest", "liquidate", "resolve", "write_off"] {
        assert!(
            seen.contains_key(kind),
            "a {kind} transaction happened: {seen:?}"
        );
    }
    assert!(
        closed_unsold,
        "F6 closed with nothing sold, after the buyers ran dry"
    );
    assert!(
        arrears_paid_first,
        "a debtor in arrears was resolved (its arrears were paid first)"
    );
}

#[test]
fn business_declares_resolve_and_write_off_only_when_claim_is_set() {
    let kinds = |resolving| {
        let manifest = debtor_manifest(1_000, 0, 0, &[], resolving);
        let mut modules = catalogue();
        modules.push(common::bank::allocation_stub());
        Model::start(manifest, &modules).unwrap().event_kinds()
    };
    let (without, with) = (kinds(false), kinds(true));
    for kind in ["resolve", "write_off"] {
        assert!(!without.iter().any(|k| k == kind), "{kind} with claim null");
        assert!(with.iter().any(|k| k == kind), "{kind} with claim set");
    }
}

#[test]
fn an_overflow_while_resolving_stops_the_run_and_never_wraps() {
    // F (0 money, closes on day 1) owes principal i64::MAX - 5 and arrears 10: their sum is not a
    // whole number. (The bank's `destroyed` cannot start high: install refuses it.)
    let big = i64::MAX - 5;
    let mut model = debtor(big, 10, 0, &[], true);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, claim) = (ids[FIRM], ids[5]);

    let error = model.step().unwrap_err();

    assert!(
        matches!(error, econlab_kernel::StepError::Process { tick: 1, .. }),
        "{error:?}"
    );
    let world = model.world();
    assert_eq!(number(world, claim, "principal"), big, "no wrap");
    assert_eq!(number(world, claim, "arrears"), 10);
    assert_eq!(world.status(claim), Ok(Status::Active));
    assert_eq!(world.status(firm), Ok(Status::Active));
}

#[test]
fn a_bank_without_collateral_is_paid_from_a_sale_and_the_run_goes_on() {
    // The bank has no `collateral`, so the claim type has no `pledged`. F owes 5,000, holds 6
    // units and 0 money, and closes; six buyers pay 1,200 each (7,200) to F, which pays the bank
    // 5,000 and leaves 2,200 for the heir. No lien exists, so nothing reads `pledged`.
    let mut manifest = selling_manifest(5_000, 0, 0, 0, 1, &[("capital", 6)]);
    common::without_property(&mut manifest, "loan", "pledged");
    let claim_group = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "loan");
    claim_group
        .unwrap()
        .values
        .retain(|(name, _)| name != "pledged");
    let bank = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "bank")
        .unwrap();
    let collateral = [
        "collateral",
        "ltv_bp",
        "worker",
        "wage",
        "labour_per_capital",
    ];
    bank.parameters
        .retain(|(name, _)| !collateral.contains(&name.as_str()));
    let mut model = start_selling(manifest);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (bank, firm, heir, claim) = (ids[BANK], ids[FIRM], ids[1], ids[5]);
    let destroyed_before = number(model.world(), bank, "destroyed");
    let heir_before = number(model.world(), heir, "money");
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let world = model.world();
    assert_eq!(number(world, bank, "destroyed"), destroyed_before + 5_000);
    assert_eq!(number(world, heir, "money"), heir_before + 2_200);
    assert_eq!(number(world, claim, "principal"), 0);
    assert_eq!(world.status(claim), Ok(Status::Ended));
    assert_eq!(world.status(firm), Ok(Status::Ended));
}

#[test]
fn business_refuses_a_claim_type_that_is_unknown_or_lacks_a_property() {
    let mut cases: Vec<(String, Manifest, &str)> = vec![];
    let mut unknown = debtor_manifest(1_000, 0, 0, &[], true);
    common::set_parameter(
        &mut unknown,
        "business",
        "claim",
        Value::String("loans".into()),
    );
    cases.push(("an unknown type".to_string(), unknown, "loans"));
    for missing in ["creditor", "debtor", "principal", "arrears", "remainder"] {
        // A second type, "debt", is the claim type minus one property; the bank keeps using "loan".
        let mut manifest = debtor_manifest(1_000, 0, 0, &[], true);
        let mut debt = manifest
            .entity_types
            .iter()
            .find(|t| t.name == "loan")
            .unwrap()
            .clone();
        debt.name = "debt".to_string();
        debt.properties.retain(|p| p.name != missing);
        manifest.entity_types.push(debt);
        common::set_parameter(
            &mut manifest,
            "business",
            "claim",
            Value::String("debt".into()),
        );
        cases.push((format!("a claim type without {missing}"), manifest, missing));
    }
    for (case, manifest, mentions) in cases {
        let mut modules = catalogue();
        modules.push(common::bank::allocation_stub());
        match Model::start(manifest, &modules) {
            Err(econlab_model::ManifestError::Install { module, reason }) => {
                assert_eq!(module, "business", "{case}: {reason}");
                assert!(
                    reason.contains(mentions),
                    "{case}: {reason:?} lacks {mentions:?}"
                );
            }
            other => panic!(
                "{case}: expected a refusal by business, got {:?}",
                other.map(|_| ())
            ),
        }
    }
}

/// The claim (entity kind "loan") starts with this `remainder`.
fn with_remainder(manifest: &mut Manifest, remainder: i64) {
    let claim = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "loan");
    let value = claim
        .unwrap()
        .values
        .iter_mut()
        .find(|(n, _)| n == "remainder");
    value.unwrap().1 = Value::Integer(remainder).into();
}

#[test]
fn a_remainder_is_forgiven_whether_the_claim_is_paid_in_full_or_written_off() {
    // Paid in full: F owes 5,000 and a sale covers it. Written off: F owes 1,000 and has nothing.
    let mut paid = selling_manifest(5_000, 0, 5, 3_000, 4_000, &[("capital", 6)]);
    with_remainder(&mut paid, 2_400_000);
    let mut written = debtor_manifest(1_000, 0, 0, &[], true);
    with_remainder(&mut written, 7);
    for (case, manifest, plain) in [("paid", paid, false), ("written off", written, true)] {
        let mut model = if plain {
            let mut modules = catalogue();
            modules.push(common::bank::allocation_stub());
            Model::start(manifest, &modules).unwrap()
        } else {
            start_selling(manifest)
        };
        let claim = model.world().entity_ids().nth(5).unwrap();
        assert_eq!(model.step(), Ok(1), "{case}");
        assert_eq!(number(model.world(), claim, "remainder"), 0, "{case}");
        assert_eq!(number(model.world(), claim, "principal"), 0, "{case}");
        assert_eq!(model.world().status(claim), Ok(Status::Ended), "{case}");
    }
}

#[test]
fn two_creditors_stop_the_run_before_any_sale_is_committed() {
    // F owes the bank 1,000 and the household 500, holds 6 units and 0 money, and could sell to
    // six buyers while worker 6 holds labour. The run stops and no sale happened.
    let mut manifest = selling_manifest(1_000, 0, 0, 0, 1, &[("capital", 6)]);
    let zero = |name: &str| (name.to_string(), Value::Integer(0).into());
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("household", 1)),
            ("debtor".to_string(), spread("firm", FIRM as u64)),
            ("principal".to_string(), Value::Integer(500).into()),
            ("rate_bp".to_string(), Value::Integer(500).into()),
            zero("accrued_since"),
            zero("remainder"),
            zero("arrears"),
            zero("pledged"),
        ],
        stocks: vec![],
    });
    let mut model = start_selling(manifest);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, buyers, banks, homes) = (ids[FIRM], &ids[9..15], ids[5], ids[15]);
    let money = |model: &Model| everyones_money(model.world());
    let before = money(&model);

    let error = model.step().unwrap_err();

    let told = format!("{error:?}");
    assert!(
        matches!(error, econlab_kernel::StepError::Process { tick: 1, .. })
            && told.contains(&format!("{banks:?}"))
            && told.contains(&format!("{homes:?}")),
        "{told}"
    );
    assert_eq!(
        model.world().stock(firm, "capital"),
        Ok(6),
        "F kept its units"
    );
    for buyer in buyers {
        assert_eq!(
            model.world().stock(*buyer, "capital"),
            Ok(10),
            "no buyer bought"
        );
    }
    assert_eq!(money(&model), before, "no money moved");
}

#[test]
fn a_debtor_with_an_open_claim_owing_nothing_closes_and_the_claim_ends_without_a_write_off() {
    // The claim has principal 0 and arrears 0. F holds 20 money (below `close_below` 1,000), so
    // it closes: the claim ends, the heir gets the 20, and nothing is written off.
    let mut manifest = debtor_manifest(0, 0, 0, &[], true);
    firm_with_money(&mut manifest, 20);
    common::set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(1_000),
    );
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, heir, claim) = (ids[FIRM], ids[1], ids[5]);
    let heir_before = number(model.world(), heir, "money");
    model.take_events();

    assert_eq!(model.step(), Ok(1), "the run must not stop");

    let world = model.world();
    assert_eq!(world.status(claim), Ok(Status::Ended));
    assert_eq!(world.status(firm), Ok(Status::Ended));
    assert_eq!(number(world, heir, "money"), heir_before + 20);
    let kinds: Vec<_> = model
        .take_events()
        .into_iter()
        .map(|e| e.info.kind)
        .collect();
    assert!(!kinds.iter().any(|k| k == "write_off"), "{kinds:?}");
}
