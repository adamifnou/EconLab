//! Inactive entities, empty days and amounts too large.

use econlab_kernel::{Status, StepError, TransactionInfo, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Setup};

mod common;
use common::{
    Installed, bakery, finish, household, module, set_parameter, uses, village_of, village_with,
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
