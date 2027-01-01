//! The bank over a year with several firms: the stock-flow identities hold every tick.

use econlab_kernel::{Event, Status, Value};
use econlab_mechanisms::accounting::{balance_sheet, flows};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::bank::{bank_world, churn};
use common::{number, property_changes, uses};

/// The money lost (`rise` false) or gained by the events of one kind, summed over every entity.
fn moved(events: &[Event], kind: &str, gained: bool) -> i64 {
    let mut total = 0;
    for event in events.iter().filter(|e| e.info.kind == kind) {
        for (_, name, before, after) in property_changes(event) {
            if let (true, Value::Integer(b), Value::Integer(a)) = (name == "money", before, after) {
                total += if gained { a - b } else { b - a }.max(0);
            }
        }
    }
    total
}

#[test]
fn the_books_balance_every_tick_of_a_year_of_lending_arrears_and_dividends() {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap()
        .count = 4;
    // Everything is repaid at each servicing, so claims end and reopen.
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(10_000));
    manifest.modules.push(uses("churn"));
    let mut modules = catalogue();
    modules.push(churn());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let lender = ids[2];
    // The install events (the capitalisation) are flow-checked too.
    let install = model.take_events();
    let flow = flows(&model, &install).unwrap();
    let capitalise = flow
        .rows
        .iter()
        .find(|row| row.name == "capitalise")
        .unwrap();
    assert_eq!(capitalise.total, 0);

    let mut kinds = std::collections::BTreeSet::new();
    let (mut arrears_seen, mut ended_seen, mut dividends) = (false, false, 0);
    for tick in 1..=360 {
        assert_eq!(model.step(), Ok(tick), "the tick-end check passes");
        let events = model.take_events();
        dividends += events.iter().filter(|e| e.info.kind == "dividend").count();

        let sheet = balance_sheet(&model).unwrap();
        for name in ["money", "reserves", "claims"] {
            let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.total, 0, "tick {tick}: {name}");
        }
        let cell = |name: &str| {
            let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
            (row.cells.iter().find(|(who, _)| *who == lender)).map_or(0, |c| c.1)
        };
        let world = model.world();
        let loans: i64 = world
            .living("loan")
            .map(|l| number(world, l, "principal"))
            .sum();
        assert_eq!(cell("claims"), loans, "tick {tick}: loans");
        let equity = cell("reserves") + cell("claims") + cell("money");
        assert_eq!(sheet.net_worth(lender), equity, "tick {tick}: equity");

        let flow = flows(&model, &events).unwrap();
        for row in &flow.rows {
            kinds.insert(row.name.clone());
            assert_eq!(row.total, 0, "tick {tick}: flow {}", row.name);
        }
        let saving = flow
            .saving
            .iter()
            .find(|(who, _)| *who == lender)
            .map_or(0, |s| s.1);
        let interest = moved(&events, "interest", false);
        assert_eq!(
            saving,
            interest - moved(&events, "dividend", true),
            "tick {tick}: saving"
        );

        arrears_seen |= world
            .living("loan")
            .any(|l| number(world, l, "arrears") > 0);
        ended_seen |= world
            .entity_ids()
            .any(|l| world.type_name(l) == Ok("loan") && world.status(l) == Ok(Status::Ended));
    }
    for kind in ["lend", "interest", "repay", "dividend", "churn"] {
        assert!(kinds.contains(kind), "a {kind} flow was checked");
    }
    assert!(arrears_seen, "some firm fell into arrears");
    assert!(ended_seen, "some claim was repaid and ended");
    assert!(dividends > 0, "the bank paid dividends");
}
