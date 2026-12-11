//! The guard of `issued_money`: Scope 3's table, row by row.

use std::cell::Cell;

use econlab_kernel::{EntityId, Status, StepError, Transaction, TransactionInfo, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{Installed, daily, holder_type, holders, module, number, policy, world_of};

/// Entities in id order: the bank, A, B, a second bank and a "late" holder.
const BANK: usize = 0;
const A: usize = 1;
const B: usize = 2;
const OTHER: usize = 3;
const LATE: usize = 4;

type Row = fn(&mut Transaction<'_>, &[EntityId]) -> Installed;

enum Expect {
    /// What each entity holds afterwards, `issued`, `destroyed`, a new holder's money and
    /// whether A was ended.
    Accepted {
        a: i64,
        b: i64,
        late: i64,
        issued: i64,
        destroyed: i64,
        new_holder: Option<i64>,
        a_ended: bool,
    },
    Refused,
}
use Expect::{Accepted, Refused};

fn get(tx: &Transaction<'_>, id: EntityId, name: &str) -> i64 {
    match tx.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

fn add(tx: &mut Transaction<'_>, id: EntityId, name: &str, by: i64) -> Installed {
    let now = get(tx, id, name);
    tx.set_property(id, name, Value::Integer(now + by))?;
    Ok(())
}

fn new_holder(tx: &mut Transaction<'_>, amount: i64) -> Installed {
    let id = tx.create_entity("household", &[("money", Value::Integer(amount))])?;
    tx.set_status(id, Status::Active)?;
    Ok(())
}

fn pays_b_4(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", -4)?;
    add(tx, e[B], "money", 4)
}

fn a_gains_3_issued_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[BANK], "issued", 3)
}

fn a_loses_3_destroyed_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", -3)?;
    add(tx, e[BANK], "destroyed", 3)
}

fn both(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[B], "money", -1)?;
    add(tx, e[BANK], "issued", 3)?;
    add(tx, e[BANK], "destroyed", 1)
}

fn a_gains_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)
}

fn a_gains_3_issued_2(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[BANK], "issued", 2)
}

fn issued_3_no_money(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[BANK], "issued", 3)
}

fn destroyed_3_no_money(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[BANK], "destroyed", 3)
}

fn a_loses_3_issued_falls_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", -3)?;
    add(tx, e[BANK], "issued", -3)
}

fn a_gains_3_destroyed_falls_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[BANK], "destroyed", -3)
}

fn a_gains_3_issued_3_on_other_bank(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[OTHER], "issued", 3)
}

fn end_a(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    tx.set_status(e[A], Status::Ended)?;
    Ok(())
}

fn pay_b_all_and_end_a(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", -10)?;
    add(tx, e[B], "money", 10)?;
    tx.set_status(e[A], Status::Ended)?;
    Ok(())
}

fn destroy_all_and_end_a(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", -10)?;
    add(tx, e[BANK], "destroyed", 10)?;
    tx.set_status(e[A], Status::Ended)?;
    Ok(())
}

fn new_holder_5_issued_5(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    new_holder(tx, 5)?;
    add(tx, e[BANK], "issued", 5)
}

fn new_holder_5(tx: &mut Transaction<'_>, _: &[EntityId]) -> Installed {
    new_holder(tx, 5)
}

fn gains_3_issued_5_destroyed_2(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[BANK], "issued", 5)?;
    add(tx, e[BANK], "destroyed", 2)
}

fn issued_up_then_back(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[BANK], "issued", 5)?;
    add(tx, e[BANK], "issued", -5)
}

fn gains_3_issued_up_5_then_down_2(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[A], "money", 3)?;
    add(tx, e[BANK], "issued", 5)?;
    add(tx, e[BANK], "issued", -2)
}

fn late_gains_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[LATE], "money", 3)
}

fn late_gains_3_issued_3(tx: &mut Transaction<'_>, e: &[EntityId]) -> Installed {
    add(tx, e[LATE], "money", 3)?;
    add(tx, e[BANK], "issued", 3)
}

const fn ok(a: i64, b: i64, issued: i64, destroyed: i64) -> Expect {
    Accepted {
        a,
        b,
        late: 0,
        issued,
        destroyed,
        new_holder: None,
        a_ended: false,
    }
}

/// Scope 3's table, then more. The flag says whether a legitimate day 1 first leaves A 7 and
/// `destroyed` 3, which only matters for rows where `destroyed` is to fall. Otherwise A 10, B 5,
/// `issued` 15 and `destroyed` 0. The row runs on day 2.
static ROWS: &[(&str, bool, Row, Expect)] = &[
    ("A pays B 4", false, pays_b_4, ok(6, 9, 15, 0)),
    (
        "A gains 3 and issued rises by 3",
        false,
        a_gains_3_issued_3,
        ok(13, 5, 18, 0),
    ),
    (
        "A loses 3 and destroyed rises by 3",
        false,
        a_loses_3_destroyed_3,
        ok(7, 5, 15, 3),
    ),
    (
        "A gains 3, B loses 1, issued +3, destroyed +1",
        false,
        both,
        ok(13, 4, 18, 1),
    ),
    ("A gains 3", false, a_gains_3, Refused),
    (
        "A gains 3 and issued rises by 2",
        false,
        a_gains_3_issued_2,
        Refused,
    ),
    (
        "issued rises by 3 and no money changes",
        false,
        issued_3_no_money,
        Refused,
    ),
    (
        "A loses 3 and issued falls by 3",
        false,
        a_loses_3_issued_falls_3,
        Refused,
    ),
    (
        "A gains 3 and issued rises by 3 on another bank",
        false,
        a_gains_3_issued_3_on_other_bank,
        Refused,
    ),
    ("A is ended holding money", false, end_a, Refused),
    (
        "A pays B everything, then is ended",
        false,
        pay_b_all_and_end_a,
        Accepted {
            a: 0,
            b: 15,
            late: 0,
            issued: 15,
            destroyed: 0,
            new_holder: None,
            a_ended: true,
        },
    ),
    (
        "A's money is destroyed, then A is ended",
        false,
        destroy_all_and_end_a,
        Accepted {
            a: 0,
            b: 5,
            late: 0,
            issued: 15,
            destroyed: 10,
            new_holder: None,
            a_ended: true,
        },
    ),
    (
        "destroyed falls by 3 and A gains 3",
        true,
        a_gains_3_destroyed_falls_3,
        Refused,
    ),
    (
        "a new holder with 5 and issued rises by 5",
        false,
        new_holder_5_issued_5,
        Accepted {
            a: 10,
            b: 5,
            late: 0,
            issued: 20,
            destroyed: 0,
            new_holder: Some(5),
            a_ended: false,
        },
    ),
    (
        "a new holder with 5, unrecorded",
        false,
        new_holder_5,
        Refused,
    ),
    (
        "destroyed rises by 3 and no money changes",
        false,
        destroyed_3_no_money,
        Refused,
    ),
    (
        "A gains 3, issued +5, destroyed +2",
        false,
        gains_3_issued_5_destroyed_2,
        ok(13, 5, 20, 2),
    ),
    (
        "issued rises by 5 and falls back, money unchanged",
        false,
        issued_up_then_back,
        ok(10, 5, 15, 0),
    ),
    (
        "A gains 3, issued +5 then -2",
        false,
        gains_3_issued_up_5_then_down_2,
        ok(13, 5, 18, 0),
    ),
    (
        "a type registered later gains 3 unrecorded",
        false,
        late_gains_3,
        Refused,
    ),
    (
        "a type registered later gains 3 and issued rises by 3",
        false,
        late_gains_3_issued_3,
        Accepted {
            a: 10,
            b: 5,
            late: 3,
            issued: 18,
            destroyed: 0,
            new_holder: None,
            a_ended: false,
        },
    ),
];

thread_local! {
    static CHOSEN: Cell<usize> = const { Cell::new(0) };
}

/// Listed after `issued_money`: registers a second bank and a type "late" with money (both
/// after the guard was added), and on day 2 runs the chosen row, after a first day that
/// destroys 3 of A's money if the row asks for it.
fn probe() -> econlab_model::Module {
    module("probe", vec![], vec![], vec![], |setup| {
        let world = setup.world();
        world.register_type(holder_type("late"))?;
        let mut tx = world.begin(TransactionInfo {
            kind: "probe".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })?;
        for kind in ["bank", "late"] {
            let id = tx.create_entity(kind, &[])?;
            tx.set_status(id, Status::Active)?;
        }
        tx.commit()?;
        let row = CHOSEN.get();
        setup.add_process(daily("go", "settlement", move |tick| {
            let ids: Vec<EntityId> = tick.entity_ids().collect();
            let (_, prelude, run, _) = &ROWS[row];
            if tick.number() == 1 && *prelude {
                let mut tx = tick.begin("prelude", None, &[], &[])?;
                a_loses_3_destroyed_3(&mut tx, &ids)?;
                tx.commit()?;
            }
            if tick.number() == 2 {
                let mut tx = tick.begin("go", None, &[], &[])?;
                run(&mut tx, &ids)?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn every_row_of_the_guard_table_gives_the_result_shown() {
    let mut modules = catalogue();
    modules.push(probe());
    for (index, (label, prelude, _, expect)) in ROWS.iter().enumerate() {
        CHOSEN.set(index);
        let mut manifest = world_of(
            vec![holders("household", 1, 10), holders("household", 1, 5)],
            policy("household", 0, "day"),
        );
        manifest.modules.push(common::uses("probe"));
        let mut model =
            Model::start(manifest, &modules).unwrap_or_else(|error| panic!("{label}: {error}"));
        assert_eq!(model.step(), Ok(1), "{label}");
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        assert_eq!(ids.len(), 5, "{label}");
        let before: Vec<Vec<i64>> = ids.iter().map(|id| snapshot(&model, *id)).collect();
        let status_before: Vec<_> = ids.iter().map(|id| model.world().status(*id)).collect();
        model.take_events();
        let (a_before, destroyed_before) = if *prelude { (7, 3) } else { (10, 0) };
        assert_eq!(before[A][0], a_before, "{label}");
        assert_eq!(before[BANK][1], destroyed_before, "{label}");

        let result = model.step();
        match (expect, result) {
            (
                Accepted {
                    a,
                    b,
                    late,
                    issued,
                    destroyed,
                    new_holder,
                    a_ended,
                },
                Ok(2),
            ) => {
                let world = model.world();
                assert_eq!(number(world, ids[A], "money"), *a, "{label}");
                assert_eq!(number(world, ids[B], "money"), *b, "{label}");
                assert_eq!(number(world, ids[LATE], "money"), *late, "{label}");
                assert_eq!(number(world, ids[BANK], "issued"), *issued, "{label}");
                assert_eq!(number(world, ids[BANK], "destroyed"), *destroyed, "{label}");
                let now: Vec<EntityId> = world.entity_ids().collect();
                assert_eq!(now.len(), 5 + usize::from(new_holder.is_some()), "{label}");
                if let Some(held) = new_holder {
                    assert_eq!(number(world, now[5], "money"), *held, "{label}");
                }
                let status = if *a_ended {
                    Status::Ended
                } else {
                    Status::Active
                };
                assert_eq!(world.status(ids[A]), Ok(status), "{label}");
                assert_eq!(model.take_events().len(), 1, "{label}");
            }
            (Refused, Err(StepError::Process { reason, .. })) => {
                assert!(
                    reason.contains("invariant issued_money/supply refused"),
                    "{label}: {reason}"
                );
                let after: Vec<Vec<i64>> = ids.iter().map(|id| snapshot(&model, *id)).collect();
                assert_eq!(after, before, "{label}");
                let status_after: Vec<_> = ids.iter().map(|id| model.world().status(*id)).collect();
                assert_eq!(status_after, status_before, "{label}");
                assert_eq!(model.world().entity_ids().count(), 5, "{label}");
                assert_eq!(model.tick(), 1, "{label}");
                assert!(model.take_events().is_empty(), "{label}");
            }
            (_, other) => panic!("{label}: unexpected outcome {other:?}"),
        }
    }
}

/// Every integer property of an entity, in the order money, destroyed, issued (0 if absent).
fn snapshot(model: &Model, id: EntityId) -> Vec<i64> {
    ["money", "destroyed", "issued"]
        .iter()
        .map(|name| match model.world().property(id, name) {
            Ok(Value::Integer(n)) => n,
            _ => 0,
        })
        .collect()
}
