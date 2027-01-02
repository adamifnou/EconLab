//! Ticket 124: with the parameter `asked`, the bank records each borrower's request, whatever it
//! is then granted. Without it nothing changes.

use econlab_kernel::{EntityId, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::bank::{bank_world, collateral_world, firm_wants, with_asked};
use common::number;

/// F is the fourth entity (after C, H and B).
const FIRM: usize = 3;

fn start(manifest: Manifest) -> (Model, EntityId) {
    let model = Model::start(manifest, &catalogue()).unwrap_or_else(|e| panic!("must start: {e}"));
    let firm = model.world().entity_ids().nth(FIRM).unwrap();
    (model, firm)
}

fn asked(model: &Model, firm: EntityId) -> i64 {
    number(model.world(), firm, "asked")
}

#[test]
fn a_short_firm_asks_for_its_gap_and_one_that_is_not_short_asks_for_nothing() {
    // Wants 10 x per 100 = 1,000. Holding 300, F asks 700 (and is granted it); holding 1,500 it
    // asks 0, overwriting the 55 it started with.
    for (money, expected) in [(300, 700), (1_500, 0)] {
        let mut manifest = bank_world();
        firm_wants(&mut manifest, money, 10);
        with_asked(&mut manifest, 55);
        let (mut model, firm) = start(manifest);
        assert_eq!(model.step(), Ok(1));
        assert_eq!(asked(&model, firm), expected, "holding {money}");
    }
}

#[test]
fn a_request_is_recorded_when_the_collateral_allows_nothing() {
    // F holds no capital, so the lien allows 0; it asks 1,000 and is granted nothing.
    let mut manifest = collateral_world();
    firm_wants(&mut manifest, 0, 10);
    with_asked(&mut manifest, 0);
    let (mut model, firm) = start(manifest);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(asked(&model, firm), 1_000);
    assert_eq!(model.world().living("loan").count(), 0);
}

/// F stops wanting on day 2, and H takes 995 from F on day 29 (leaving 5). F wants 1,000 again
/// from day 31.
fn short_then_wanting() -> econlab_model::Module {
    common::module("short_then_wanting", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("plan", "demographics", |tick| {
            let number = tick.number();
            let firm = tick.entity_ids().nth(FIRM).unwrap();
            let h = tick.entity_ids().nth(1).unwrap();
            let mut tx = tick.begin("plan", None, &[], &[])?;
            match number {
                2 | 31 => {
                    let hiring = if number == 2 { 0 } else { 10 };
                    tx.set_property(firm, "hiring", Value::Integer(hiring))?;
                }
                29 => {
                    let money = |id| match tx.property(id, "money") {
                        Ok(Value::Integer(n)) => n,
                        other => panic!("{other:?}"),
                    };
                    let (a, b) = (money(firm), money(h));
                    tx.set_property(firm, "money", Value::Integer(a - 995))?;
                    tx.set_property(h, "money", Value::Integer(b + 995))?;
                }
                _ => return Ok(()),
            }
            common::finish(tx)
        }));
        Ok(())
    })
}

fn arrears_world(with: bool) -> Manifest {
    let mut manifest = bank_world();
    firm_wants(&mut manifest, 0, 10);
    if with {
        with_asked(&mut manifest, 55);
    }
    manifest.modules.push(common::uses("short_then_wanting"));
    manifest
}

fn catalogue_with_plan() -> Vec<econlab_model::Module> {
    let mut modules = catalogue();
    modules.push(short_then_wanting());
    modules
}

#[test]
fn a_request_is_recorded_while_the_borrower_is_in_arrears_and_is_granted_nothing() {
    let mut model = Model::start(arrears_world(true), &catalogue_with_plan()).unwrap();
    let firm = model.world().entity_ids().nth(FIRM).unwrap();
    for day in 1..=30 {
        assert_eq!(model.step(), Ok(day));
    }
    // Day 30: F held 5, paid it as interest and owes 4 in arrears.
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(number(model.world(), loans[0], "arrears"), 4);
    assert_eq!(asked(&model, firm), 0, "day 30: F wants nothing");
    assert_eq!(model.step(), Ok(31));
    assert_eq!(asked(&model, firm), 1_000, "day 31: F asks, owing arrears");
    assert_eq!(number(model.world(), loans[0], "principal"), 1_000);
}

#[test]
fn a_request_is_recorded_when_the_bank_has_no_room() {
    // Capital 0: equity 0 and no room to lend.
    let mut manifest = bank_world();
    firm_wants(&mut manifest, 0, 10);
    with_asked(&mut manifest, 0);
    let bank = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "bank")
        .unwrap();
    for (name, value) in &mut bank.parameters {
        if name == "capital" || name == "minimum_capital" {
            *value = Value::Integer(0);
        }
    }
    let (mut model, firm) = start(manifest);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.world().living("loan").count(), 0);
    assert_eq!(asked(&model, firm), 1_000);
}

#[test]
fn without_the_parameter_the_events_are_the_same_and_nothing_is_written() {
    let run = |with: bool| {
        let mut manifest = arrears_world(false);
        if with {
            // The property exists and holds 55, but `bank` is not told to write it.
            with_asked(&mut manifest, 55);
            let bank = manifest
                .modules
                .iter_mut()
                .find(|m| m.id == "bank")
                .unwrap();
            bank.parameters.retain(|(name, _)| name != "asked");
        }
        let mut model = Model::start(manifest, &catalogue_with_plan()).unwrap();
        let mut events = model.take_events();
        for day in 1..=65 {
            assert_eq!(model.step(), Ok(day));
            events.extend(model.take_events());
        }
        let firm = model.world().entity_ids().nth(FIRM).unwrap();
        (events, model.world().property(firm, "asked").ok())
    };
    let (plain, _) = run(false);
    let (declared, held) = run(true);
    assert!(plain.iter().any(|e| e.info.kind == "lend"));
    assert_eq!(plain, declared);
    assert_eq!(held, Some(Value::Integer(55)));
}
