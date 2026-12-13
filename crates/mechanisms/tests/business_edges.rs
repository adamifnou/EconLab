//! `business` at its edges: wear statistics, conservation, closing, inactive and missing
//! entities, and amounts near the `i64` limit.

use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Event, Status, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::business::{Bakery, Plan, adjusting_with_business, business_manifest, wearing};
use common::population::id;
use common::{deactivating, everyones_money, market_modules, of_type, run, set_parameter};

const PLAN: Plan = Plan {
    hours_per_capital: 2,
    labour_per_capital: 2,
    invest: 0,
};

fn bakery(money: i64, bread: i64, capital: i64) -> Bakery {
    Bakery {
        money,
        bread,
        capital,
    }
}

/// Sets what the household (entity 0) holds.
fn household_money(manifest: &mut Manifest, money: i64) {
    let values = &mut manifest.initial[0].values;
    values.retain(|(name, _)| name != "money");
    values.push(("money".to_string(), Value::Integer(money).into()));
}

fn owned(mut manifest: Manifest) -> Manifest {
    manifest.initial[1]
        .values
        .push(("owner".to_string(), Value::Reference(id(0)).into()));
    manifest
}

// ---- 1. Wear statistics ----

#[test]
fn over_a_year_the_capital_worn_out_among_10_000_units_is_within_4_deviations() {
    // Each daily run, the n units then held each wear with chance p = 100 / 100,000, so the
    // total worn is a sum of binomials: mean p * (the sum of the n), variance p (1 - p) * (the
    // sum of the n), with each n read from the world before the run.
    let p = 100.0 / 100_000.0;
    for seed in 1..=3 {
        let manifest = wearing(business_manifest(&PLAN, &bakery(0, 0, 10_000)), 100, seed);
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let bakery = model.world().entity_ids().nth(1).unwrap();
        let (mut held_in_runs, mut held) = (0.0, 10_000);
        for _ in 0..365 {
            held_in_runs += held as f64;
            model.step().unwrap();
            model.take_events();
            held = model.world().stock(bakery, "capital").unwrap();
        }
        let worn = (10_000 - held) as f64;
        let (mean, deviation) = (p * held_in_runs, (p * (1.0 - p) * held_in_runs).sqrt());
        assert!(
            (worn - mean).abs() <= 4.0 * deviation,
            "seed {seed}: {worn} worn, expected {mean} +- {deviation}"
        );
    }
}

// ---- 2 and 3. Conservation and closing ----

/// What each resource gains in an event (negative when it loses): added and made count,
/// removed, expired and used up count against, transfers cancel.
fn net(event: &Event) -> BTreeMap<String, i64> {
    let mut net = BTreeMap::new();
    let mut add =
        |resource: &str, amount: i64| *net.entry(resource.to_string()).or_insert(0) += amount;
    for change in &event.changes {
        match change {
            Change::Added {
                resource, amount, ..
            } => add(resource, *amount),
            Change::Removed {
                resource, amount, ..
            }
            | Change::Expired {
                resource, amount, ..
            } => {
                add(resource, -amount);
            }
            Change::Transformed {
                inputs, outputs, ..
            } => {
                inputs
                    .iter()
                    .for_each(|(resource, amount)| add(resource, -amount));
                outputs
                    .iter()
                    .for_each(|(resource, amount)| add(resource, *amount));
            }
            _ => {}
        }
    }
    net
}

/// The change of every entity's money in an event, as (entity, before, after).
fn money_changes(event: &Event) -> Vec<(EntityId, i64, i64)> {
    event
        .changes
        .iter()
        .filter_map(|change| match change {
            Change::Property {
                entity,
                name,
                before: Value::Integer(b),
                after: Value::Integer(a),
            } if name == "money" => Some((*entity, *b, *a)),
            _ => None,
        })
        .collect()
}

#[test]
fn money_never_changes_and_capital_and_bread_only_appear_by_building_and_producing() {
    let mut closes = 0;
    for seed in 1..=2 {
        let mut model = Model::start(adjusting_with_business(5, seed), &catalogue()).unwrap();
        for day in 1..=3 * 365 {
            model.step().unwrap();
            assert_eq!(
                everyones_money(model.world()).iter().sum::<i64>(),
                6000,
                "seed {seed}, day {day}"
            );
            for event in model.take_events() {
                let kind = event.info.kind.as_str();
                if kind == "setup" {
                    continue; // the starting stocks
                }
                let label = format!("seed {seed}, day {day}, {kind}");
                assert_eq!(
                    money_changes(&event).iter().map(|c| c.2 - c.1).sum::<i64>(),
                    0,
                    "{label}"
                );
                for (resource, made) in [("capital", "build"), ("bread", "produce")] {
                    let gained = net(&event).get(resource).copied().unwrap_or(0);
                    assert!(
                        gained <= 0 || kind == made,
                        "{label}: {resource} rose by {gained}"
                    );
                    assert!(
                        !event.changes.iter().any(
                            |c| matches!(c, Change::Added { resource: r, .. } if r == resource)
                        ),
                        "{label}: {resource} added from nothing"
                    );
                }
                if kind == "close" {
                    closes += 1;
                    let closed = event.info.source.unwrap();
                    let world = model.world();
                    assert_eq!(world.status(closed), Ok(Status::Ended), "{label}");
                    assert_eq!(world.stock(closed, "capital"), Ok(0), "{label}");
                    assert_eq!(world.stock(closed, "bread"), Ok(0), "{label}");
                    assert_eq!(
                        world.property(closed, "money"),
                        Ok(Value::Integer(0)),
                        "{label}"
                    );
                    // Everything went to one entity, which gained what the business lost.
                    let gains: Vec<_> = money_changes(&event)
                        .into_iter()
                        .filter(|c| c.0 != closed)
                        .collect();
                    let lost = money_changes(&event)
                        .into_iter()
                        .find(|c| c.0 == closed)
                        .map_or(0, |c| c.1);
                    assert_eq!(
                        gains.iter().map(|c| c.2 - c.1).sum::<i64>(),
                        lost,
                        "{label}"
                    );
                    let receivers: Vec<_> = event
                        .changes
                        .iter()
                        .filter_map(|c| match c {
                            Change::Transferred {
                                from, to, resource, ..
                            } if *from == closed && resource != "capital" => Some(*to),
                            _ => None,
                        })
                        .chain(gains.iter().map(|c| c.0))
                        .collect();
                    let state = of_type(world, "state")[0];
                    assert!(
                        event.changes.iter().all(
                            |c| !matches!(c, Change::Transferred { from, to, resource, .. }
                            if *from == closed && resource == "capital" && *to != state)
                        ),
                        "{label}: capital went elsewhere than the recipient"
                    );
                    assert!(
                        receivers.windows(2).all(|pair| pair[0] == pair[1]),
                        "{label}: {receivers:?}"
                    );
                }
            }
        }
    }
    assert!(closes > 0, "no business closed, so closing was not tested");
}

// ---- 4. Inactive and missing entities ----

fn touches(event: &Event, entity: EntityId) -> bool {
    event.info.source == Some(entity)
        || event.changes.iter().any(|change| match change {
            Change::Created { entity: e }
            | Change::Property { entity: e, .. }
            | Change::Status { entity: e, .. }
            | Change::Added { entity: e, .. }
            | Change::Removed { entity: e, .. }
            | Change::Expired { entity: e, .. }
            | Change::Transformed { entity: e, .. } => *e == entity,
            Change::Transferred { from, to, .. } => *from == entity || *to == entity,
        })
}

#[test]
fn an_inactive_business_takes_no_part() {
    // It would plan, wear out, close and pay if it were active.
    let mut manifest = owned(business_manifest(&PLAN, &bakery(100, 0, 4)));
    set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(1_000),
    );
    let manifest = wearing(manifest, 100_000, 1);
    let day = run(deactivating(manifest, &[1], &[]));
    for kind in ["plan", "build", "wear", "close", "pay", "found"] {
        assert!(
            !day.events
                .iter()
                .any(|e| e.info.kind == kind && touches(e, day.ids[1])),
            "{kind}"
        );
    }
    assert_eq!(day.stock(1, "capital"), 4);
    assert_eq!(day.money(1), 100);
    assert_eq!(day.money(0), 0);
    assert_eq!(day.model.world().status(day.ids[1]), Ok(Status::Inactive));
    assert_eq!(
        day.model.world().property(day.ids[1], "hiring"),
        Ok(Value::Integer(0))
    );
}

#[test]
fn an_inactive_household_founds_nothing() {
    let mut manifest = business_manifest(&PLAN, &bakery(0, 0, 0));
    household_money(&mut manifest, 50);
    set_parameter(&mut manifest, "business", "stake", Value::Integer(5));
    set_parameter(
        &mut manifest,
        "business",
        "founding",
        Value::Integer(100_000),
    );
    let day = run(deactivating(manifest, &[0], &[]));
    assert_eq!(day.count("found"), 0);
    assert_eq!(day.money(0), 50);
    assert_eq!(day.model.world().entity_ids().count(), 3);
}

#[test]
fn a_day_with_no_businesses_or_households_completes() {
    let mut manifest = business_manifest(&PLAN, &bakery(0, 0, 0));
    manifest.initial[0].count = 0;
    manifest.initial[1].count = 0;
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    for _ in 0..3 {
        model.step().unwrap();
    }
    assert!(model.take_events().iter().all(|e| {
        !["plan", "build", "wear", "close", "pay", "found"].contains(&e.info.kind.as_str())
    }));
}

// ---- 5. Amounts near the limit ----

const MAX: i64 = i64::MAX;

fn limit_world(money: i64, owner_money: i64, capital: i64, close_below: i64) -> Manifest {
    let mut manifest = owned(business_manifest(&PLAN, &bakery(money, 0, capital)));
    household_money(&mut manifest, owner_money);
    set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(close_below),
    );
    manifest
}

#[test]
fn a_business_holding_nearly_the_limit_pays_and_closes_correctly() {
    // Pays: no capital, so tomorrow it hires 2 hours and keeps 2; the owner gets the rest.
    let day = run(limit_world(MAX, 0, 0, 0));
    assert_eq!([day.money(0), day.money(1)], [MAX - 2, 2]);
    // Closes: it holds less than `close_below`; the owner gets the money, the recipient the capital.
    let day = run(limit_world(MAX - 1, 0, 3, MAX));
    assert_eq!([day.money(0), day.money(1)], [MAX - 1, 0]);
    assert_eq!(day.stock(0, "capital"), 0);
    assert_eq!(day.stock(2, "capital"), 3);
}

#[test]
fn passing_the_limit_stops_the_simulation_with_an_error_and_changes_nothing() {
    let cases = [
        ("pay", limit_world(MAX - 1, 10, 0, 0)),
        ("close", limit_world(MAX - 1, 10, 0, MAX)),
        // 2 hours per unit of capital: the capacity is more than an i64.
        ("capacity", limit_world(0, 0, MAX / 2 + 1, 0)),
    ];
    for (what, manifest) in cases {
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<_> = model.world().entity_ids().collect();
        assert!(model.step().is_err(), "{what}");
        assert_eq!(
            model.world().property(ids[1], "money"),
            Ok(Value::Integer(if what == "capacity" { 0 } else { MAX - 1 })),
            "{what}"
        );
        assert_eq!(model.world().status(ids[1]), Ok(Status::Active), "{what}");
    }
}
