//! The module `business`: each run (ticket 16, Scope 4), starting with Wear.

use std::cell::Cell;

use common::business::{Bakery, Plan, business_manifest, wearing};
use common::{daily, module, run, run_with, uses};
use common::{deactivating, set_parameter};
use econlab_kernel::{Status, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Category;

mod common;

const CAPITAL: i64 = 10;

fn world(wear: i64, seed: u64) -> econlab_model::Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 100,
        bread: 0,
        capital: CAPITAL,
    };
    wearing(business_manifest(&plan, &bakery), wear, seed)
}

#[test]
fn a_wear_of_100_000_removes_all_capital_in_one_event_and_0_removes_none() {
    let day = run(world(100_000, 1));
    assert_eq!(day.stock(1, "capital"), 0);
    let events: Vec<_> = day
        .events
        .iter()
        .filter(|e| e.info.kind == "wear")
        .collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].info.source, Some(day.ids[1]));

    let day = run(world(0, 1));
    assert_eq!(day.stock(1, "capital"), CAPITAL);
    assert_eq!(day.count("wear"), 0);
}

thread_local! {
    static WEAR: Cell<i64> = const { Cell::new(0) };
    static WORN: Cell<i64> = const { Cell::new(0) };
}

/// Stands in for `business`: a process of the same name and phase draws the same stream
/// ("wear", for the bakery) and counts the units whose draw is below the chance.
fn install_probe(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("run", "settlement", |tick| {
        let bakery = tick.entity_ids().nth(1).unwrap();
        let mut draws = tick.random("wear").for_entity(bakery);
        let mut worn = 0;
        for _ in 0..CAPITAL {
            worn += i64::from(draws.between(0, 99_999)? < WEAR.get());
        }
        WORN.set(worn);
        Ok(())
    }));
    Ok(())
}

#[test]
fn each_unit_wears_when_its_draw_from_the_wear_stream_is_below_the_chance() {
    let mut partial = 0;
    for seed in 1..=8 {
        // The same world without `business`, with the probe where it was.
        let mut manifest = world(30_000, seed);
        let at = manifest
            .modules
            .iter()
            .position(|m| m.id == "business")
            .unwrap();
        manifest.modules[at] = uses("business");
        WEAR.set(30_000);
        let mut modules = catalogue();
        modules.retain(|m| m.id != "business");
        modules.push(common::demand_stub(2));
        modules.push(common::money_stub());
        modules.push(module(
            "business",
            vec![Category::Ownership],
            vec![],
            vec![],
            install_probe,
        ));
        modules.push(common::module(
            "labour_supply",
            vec![],
            vec![],
            vec![],
            |_| Ok(()),
        ));
        run_with(manifest, &modules);
        let worn = WORN.get();
        partial += i64::from(0 < worn && worn < CAPITAL);

        let day = run(world(30_000, seed));
        assert_eq!(day.stock(1, "capital"), CAPITAL - worn, "seed {seed}");
        assert_eq!(day.count("wear"), usize::from(worn > 0), "seed {seed}");
    }
    assert!(
        partial > 0,
        "the probe never saw a partial wear: the test proves nothing"
    );
}

// ---- Close ----

#[derive(Clone, Copy)]
enum Owner {
    Active,
    Nobody,
    Inactive,
}

/// The world of 5 money, 3 loaves and 10 capital, in a business that closes below 10, run for
/// a day. Entities: 0 the household, 1 the bakery, 2 the state.
fn closing(owner: Owner, money: i64) -> common::Day {
    let mut manifest = world(0, 1);
    manifest.initial[1]
        .values
        .retain(|(name, _)| name != "money");
    manifest.initial[1]
        .values
        .push(("money".to_string(), Value::Integer(money)));
    manifest.initial[1].stocks.push(("bread".to_string(), 3));
    set_parameter(&mut manifest, "business", "close_below", Value::Integer(10));
    if !matches!(owner, Owner::Nobody) {
        let household = Value::Reference(common::population::id(0));
        manifest.initial[1]
            .values
            .push(("owner".to_string(), household));
    }
    if matches!(owner, Owner::Inactive) {
        manifest = deactivating(manifest, &[0], &[]);
    }
    run(manifest)
}

#[test]
fn a_business_below_close_below_gives_everything_to_its_owner_or_else_the_recipient_and_ends() {
    for (owner, receiver) in [(Owner::Active, 0), (Owner::Nobody, 2), (Owner::Inactive, 2)] {
        let day = closing(owner, 5);
        let world = day.model.world();
        assert_eq!(world.status(day.ids[1]), Ok(Status::Ended));
        assert_eq!(day.count("close"), 1);
        let close = day.events.iter().find(|e| e.info.kind == "close").unwrap();
        assert_eq!(close.info.source, Some(day.ids[1]));
        for resource in ["bread", "capital"] {
            assert_eq!(day.stock(1, resource), 0, "{resource}");
        }
        assert_eq!(day.money(1), 0);
        assert_eq!(day.stock(receiver, "bread"), 3);
        assert_eq!(day.stock(receiver, "capital"), 10);
        assert_eq!(day.money(receiver), 5);
    }
}

#[test]
fn a_business_with_at_least_close_below_stays_open() {
    let day = closing(Owner::Active, 10);
    assert_eq!(day.model.world().status(day.ids[1]), Ok(Status::Active));
    assert_eq!(day.count("close"), 0);
    assert_eq!(day.stock(1, "capital"), 10);
    assert_eq!(day.stock(1, "bread"), 3);
}
