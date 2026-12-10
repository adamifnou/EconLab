//! Inactive entities, empty days and amounts too large.

use econlab_kernel::{Change, EntityId, Status, StepError, TransactionInfo, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Setup};

mod common;
use common::{
    Installed, bakery, finish, household, module, set_parameter, transfers, uses, village_of,
    village_with,
};

// Deactivates the second entity (a household) and the fifth (the first bakery).
fn install_deactivate(setup: &mut Setup<'_>) -> Installed {
    let ids: Vec<_> = setup.world().entity_ids().collect();
    let mut tx = setup.world().begin(TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    tx.set_status(ids[1], Status::Inactive)?;
    tx.set_status(ids[4], Status::Inactive)?;
    finish(tx)
}

#[test]
fn inactive_households_and_producers_take_no_part() {
    let mut manifest = village_of(vec![
        household(3, 8, 0),
        household(3, 8, 4),
        household(3, 8, 0),
        household(3, 8, 0),
        bakery(5),
        bakery(0),
    ]);
    manifest.modules.push(uses("deactivate"));
    let mut modules = catalogue();
    modules.push(module(
        "deactivate",
        vec![],
        vec![],
        vec![],
        install_deactivate,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let world = model.world();
    // Three active households give 24 hours to the one active bakery: 12 loaves for 9 wanted.
    assert_eq!(world.stock(ids[5], "bread"), Ok(3));
    for active in [0, 2, 3] {
        assert_eq!(world.stock(ids[active], "bread"), Ok(0));
        assert_eq!(world.property(ids[active], "unmet"), Ok(Value::Integer(0)));
    }
    // The inactive household did not work, was not fed and did not eat.
    assert_eq!(world.stock(ids[1], "labour"), Ok(0));
    assert_eq!(world.stock(ids[1], "bread"), Ok(4));
    assert_eq!(world.property(ids[1], "wanted"), Ok(Value::Integer(0)));
    // The inactive bakery received nothing and gave nothing.
    assert_eq!(world.stock(ids[4], "labour"), Ok(0));
    assert_eq!(world.stock(ids[4], "bread"), Ok(5));
}

#[test]
fn a_day_still_completes_without_producers_households_labour_or_bread() {
    // No producers: the labour is not assigned and expires; households go hungry.
    let mut model = Model::start(
        village_of(vec![household(3, 8, 0), household(3, 8, 0)]),
        &catalogue(),
    )
    .unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.world().stock(ids[0], "labour"), Ok(0));
    assert_eq!(
        model.world().property(ids[0], "unmet"),
        Ok(Value::Integer(3))
    );

    // No households.
    let mut model = Model::start(village_of(vec![bakery(5)]), &catalogue()).unwrap();
    let baker = model.world().entity_ids().next().unwrap();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.world().stock(baker, "bread"), Ok(5));

    // No labour, but bread: 4 loaves for 6 wanted give 2 each.
    let mut model = Model::start(village_with(&[3, 3], 4), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(
        model.world().property(ids[0], "unmet"),
        Ok(Value::Integer(1))
    );

    // No labour and no bread.
    let mut model = Model::start(village_with(&[3, 3], 0), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(
        model.world().property(ids[0], "unmet"),
        Ok(Value::Integer(3))
    );
}

#[test]
fn a_day_with_nothing_to_do_records_no_events() {
    for groups in [vec![bakery(0)], vec![household(0, 0, 0), bakery(0)]] {
        let mut model = Model::start(village_of(groups), &catalogue()).unwrap();
        model.step().unwrap();
        let events = model.take_events();
        assert!(
            events.iter().all(|event| event.info.tick == 0),
            "{events:?}"
        );
    }
}

fn too_large() -> Vec<(&'static str, Manifest)> {
    let max = Value::Integer(i64::MAX);
    let mut good_per_batch = village_of(vec![household(3, 2, 0), bakery(0)]);
    set_parameter(
        &mut good_per_batch,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut good_per_batch, "recipe", "good_per_batch", max.clone());
    let mut reserve = village_with(&[1], 0);
    set_parameter(&mut reserve, "subsistence", "reserve", max);
    vec![
        (
            "hours",
            village_of(vec![
                household(3, i64::MAX, 0),
                household(3, i64::MAX, 0),
                bakery(0),
            ]),
        ),
        ("good_per_batch", good_per_batch),
        ("need and reserve", reserve),
        (
            "sum of wanted",
            village_of(vec![
                household(i64::MAX, 0, 0),
                household(i64::MAX, 0, 0),
                bakery(0),
            ]),
        ),
    ]
}

#[test]
fn an_amount_too_large_for_i64_stops_the_simulation_with_an_error_not_a_panic() {
    for (name, manifest) in too_large() {
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let first = model.step();
        assert!(
            matches!(first, Err(StepError::Process { tick: 1, .. })),
            "{name}: {first:?}"
        );
        assert_eq!(model.step(), first, "{name}");
    }
}

// On day 2, before anything else: stocks up the second household (index 1) and the first
// bakery (index 4) and the second bakery (index 5), then deactivates the first two.
fn install_stock_up_and_deactivate(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(common::daily("shake", "demographics", |tick| {
        if tick.number() != 2 {
            return Ok(());
        }
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("stock_up", None, &[], &[])?;
        tx.add(ids[1], "bread", 2)?;
        tx.add(ids[1], "labour", 3)?;
        tx.add(ids[4], "bread", 4)?;
        tx.add(ids[4], "labour", 8)?;
        tx.add(ids[5], "bread", 6)?;
        finish(tx)?;
        let mut tx = tick.begin("deactivate", None, &[], &[])?;
        tx.set_status(ids[1], Status::Inactive)?;
        tx.set_status(ids[4], Status::Inactive)?;
        finish(tx)
    }));
    Ok(())
}

fn named(change: &Change) -> Vec<EntityId> {
    match change {
        Change::Created { entity }
        | Change::Property { entity, .. }
        | Change::Status { entity, .. }
        | Change::Added { entity, .. }
        | Change::Removed { entity, .. }
        | Change::Expired { entity, .. }
        | Change::Transformed { entity, .. } => vec![*entity],
        Change::Transferred { from, to, .. } => vec![*from, *to],
    }
}

#[test]
fn entities_made_inactive_after_a_hungry_day_are_left_out_of_every_process() {
    // Four households offering 1 hour each and two bakeries: day 1 makes nothing (8 hours
    // make a batch), so every household is hungry and wants 3.
    let mut manifest = village_of(vec![
        household(3, 1, 0),
        household(3, 1, 0),
        household(3, 1, 0),
        household(3, 1, 0),
        bakery(0),
        bakery(0),
    ]);
    manifest.modules.push(uses("stock_up"));
    let mut modules = catalogue();
    modules.push(module(
        "stock_up",
        vec![],
        vec![],
        vec![],
        install_stock_up_and_deactivate,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    assert_eq!(
        model.world().property(ids[1], "unmet"),
        Ok(Value::Integer(3))
    );
    model.step().unwrap();
    let events = model.take_events();
    let inactive = [ids[1], ids[4]];
    for event in events.iter().filter(|event| event.info.tick == 2) {
        if ["stock_up", "deactivate", "expire"].contains(&event.info.kind.as_str()) {
            continue;
        }
        for change in &event.changes {
            assert!(
                named(change).iter().all(|id| !inactive.contains(id)),
                "{} names an inactive entity: {change:?}",
                event.info.kind
            );
        }
    }
    // The three active households share the second bakery's 6 loaves.
    let bread = "bread".to_string();
    assert_eq!(
        transfers(&events, 2, "allocate"),
        [
            (ids[5], ids[0], bread.clone(), 2),
            (ids[5], ids[2], bread.clone(), 2),
            (ids[5], ids[3], bread, 2),
        ]
    );
}

// On day 1, in the production phase and before recipe: deactivates the first bakery.
fn install_deactivate_in_production(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(common::daily("shake", "production", |tick| {
        if tick.number() == 1 {
            let baker = tick.entity_ids().nth(2).unwrap();
            let mut tx = tick.begin("deactivate", None, &[], &[])?;
            tx.set_status(baker, Status::Inactive)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_producer_made_inactive_after_labour_was_assigned_makes_nothing() {
    // 8 hours each go to the two bakeries, enough for a batch apiece.
    let mut manifest = village_of(vec![
        household(3, 8, 0),
        household(3, 8, 0),
        bakery(0),
        bakery(0),
    ]);
    manifest.modules.insert(0, uses("late_shake"));
    let mut modules = catalogue();
    modules.push(module(
        "late_shake",
        vec![],
        vec![],
        vec![],
        install_deactivate_in_production,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let produced: Vec<_> = model
        .take_events()
        .into_iter()
        .filter(|event| event.info.kind == "produce")
        .flat_map(|event| event.changes)
        .collect();
    assert_eq!(
        produced,
        [Change::Transformed {
            entity: ids[3],
            inputs: vec![("labour".to_string(), 8)],
            outputs: vec![("bread".to_string(), 4)],
        }]
    );
    assert_eq!(model.world().stock(ids[2], "bread"), Ok(0));
}

// On day 1, after planning and before allocation: makes the first household's `urgent` one
// above its `wanted`, and the second household's 0.
fn install_urgent_above_wanted(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(common::daily("shake", "production", |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let Value::Integer(wanted) = tick.property(ids[0], "wanted")? else {
            panic!("wanted is a whole number");
        };
        let mut tx = tick.begin("shake", None, &[], &[])?;
        tx.set_property(ids[0], "urgent", Value::Integer(wanted + 1))?;
        tx.set_property(ids[1], "urgent", Value::Integer(0))?;
        finish(tx)
    }));
    Ok(())
}

#[test]
fn an_urgent_above_wanted_stops_the_simulation_with_an_error_in_every_case_of_the_two_rounds() {
    // Two households wanting 3 each (6 in all), and urgent 4 and 0: so the bakery's bread is
    // above everything wanted, between the urgent and the wanted, or below the urgent.
    for (case, bread) in [("plenty", 10), ("between", 5), ("shortage", 3)] {
        let mut manifest = village_with(&[3, 3], bread);
        manifest.modules.push(uses("shake"));
        let mut modules = catalogue();
        modules.push(module(
            "shake",
            vec![],
            vec![],
            vec![],
            install_urgent_above_wanted,
        ));
        let mut model = Model::start(manifest, &modules).unwrap();
        let ids: Vec<_> = model.world().entity_ids().collect();
        let first = model.step();
        let Err(StepError::Process {
            tick: 1,
            process,
            reason,
            ..
        }) = &first
        else {
            panic!("{case}: {first:?}");
        };
        assert_eq!(process, "administrative_allocation/goods", "{case}");
        assert!(reason.contains("urgent"), "{case}: {reason}");
        assert_eq!(model.step(), first, "{case}");
        assert_eq!(model.world().stock(ids[2], "bread"), Ok(bread), "{case}");
        for household in &ids[..2] {
            assert_eq!(model.world().stock(*household, "bread"), Ok(0), "{case}");
        }
        assert!(transfers(&model.take_events(), 1, "allocate").is_empty());
    }
}
