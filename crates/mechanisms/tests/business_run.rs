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
        .push(("money".to_string(), Value::Integer(money).into()));
    manifest.initial[1].stocks.push(("bread".to_string(), 3));
    set_parameter(&mut manifest, "business", "close_below", Value::Integer(10));
    if !matches!(owner, Owner::Nobody) {
        let household = Value::Reference(common::population::id(0));
        manifest.initial[1]
            .values
            .push(("owner".to_string(), household.into()));
    }
    if matches!(owner, Owner::Inactive) {
        manifest = deactivating(manifest, &[0], &[]);
    }
    run(manifest)
}

#[test]
fn a_business_below_close_below_gives_its_capital_to_the_recipient_and_the_rest_to_its_owner_or_else_the_recipient_and_ends()
 {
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
        // Capital always goes to the recipient (2), the rest to the owner if there is one.
        assert_eq!(day.stock(2, "capital"), 10);
        if receiver != 2 {
            assert_eq!(day.stock(receiver, "capital"), 0);
        }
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

// ---- Pay ----

/// A business of 4 capital (capacity 8) with this much money and bread unsold, keeping `keep`
/// a hour, run for a day. Tomorrow's hiring is 10 when sold out (8 and 25% of 8, which is 2),
/// and 8 when some bread is unsold. Entities: 0 the household, 1 the bakery, 2 the state.
fn paying(owned: bool, bread: i64, money: i64, keep: i64) -> common::Day {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money,
        bread,
        capital: 4,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    set_parameter(
        &mut manifest,
        "business",
        "keep_per_hour",
        Value::Integer(keep),
    );
    if owned {
        let household = Value::Reference(common::population::id(0));
        manifest.initial[1]
            .values
            .push(("owner".to_string(), household.into()));
    }
    run(manifest)
}

#[test]
fn a_business_pays_what_is_above_keep_per_hour_times_tomorrows_hiring_to_its_owner() {
    // (bread unsold, keep a hour, paid out of 100): keeps 10 when sold out, 8 when not.
    for (bread, keep, paid) in [(0, 1, 90), (3, 1, 92), (0, 3, 70), (3, 0, 100)] {
        let day = paying(true, bread, 100, keep);
        let context = format!("bread {bread}, keep {keep}");
        assert_eq!(day.money(0), paid, "{context}");
        assert_eq!(day.money(1), 100 - paid, "{context}");
        assert_eq!(day.money(2), 0, "{context}");
        assert_eq!(day.count("pay"), 1, "{context}");
        let pay = day.events.iter().find(|e| e.info.kind == "pay").unwrap();
        assert_eq!(pay.info.source, Some(day.ids[1]), "{context}");
    }
}

#[test]
fn a_business_without_an_owner_pays_the_recipient() {
    let day = paying(false, 0, 100, 1);
    assert_eq!([day.money(0), day.money(1), day.money(2)], [0, 10, 90]);
    assert_eq!(day.count("pay"), 1);
}

#[test]
fn a_business_holding_no_more_than_it_keeps_pays_nothing() {
    // Sold out keeps 10 at 1 an hour; with bread unsold, 8.
    for (bread, money) in [(0, 10), (0, 4), (3, 8)] {
        let day = paying(true, bread, money, 1);
        assert_eq!([day.money(0), day.money(1)], [0, money], "bread {bread}");
        assert_eq!(day.count("pay"), 0, "bread {bread}");
    }
}

// ---- Found ----

const STAKE: i64 = 5;

/// Entities: households 0, 1 and 2 holding 50, 3 and 7 money, the bakery 3 (holding nothing,
/// so Close and Pay change nothing), the state 4; with a `stake` of 5. A new business is 5, ...
fn founding_world(founding: i64, seed: u64) -> econlab_model::Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 0,
        bread: 0,
        capital: 0,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    let household = |money: i64| econlab_model::EntityGroup {
        entity_type: "household".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(money).into())],
        stocks: vec![],
    };
    let rest = manifest.initial.split_off(1);
    manifest.initial = vec![household(50), household(3), household(7)];
    manifest.initial.extend(rest);
    set_parameter(&mut manifest, "business", "stake", Value::Integer(STAKE));
    set_parameter(
        &mut manifest,
        "business",
        "founding",
        Value::Integer(founding),
    );
    manifest.seed = seed;
    manifest
}

/// The businesses a day created, as (owner, money, status), in creation order.
fn founded(day: &common::Day) -> Vec<(Value, i64, Status)> {
    let world = day.model.world();
    world
        .entity_ids()
        .skip(5)
        .map(|id| {
            (
                world.property(id, "owner").unwrap(),
                common::money_of(world, id),
                world.status(id).unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_household_able_to_pay_the_stake_founds_a_business_with_it_when_founding_is_100_000() {
    let day = run(founding_world(100_000, 1));
    let owner = |number| Value::Reference(common::population::id(number));
    assert_eq!(
        founded(&day),
        vec![
            (owner(0), STAKE, Status::Active),
            (owner(2), STAKE, Status::Active)
        ]
    );
    assert_eq!([day.money(0), day.money(1), day.money(2)], [45, 3, 2]);
    assert_eq!(day.count("found"), 2);
    let sources: Vec<_> = day
        .events
        .iter()
        .filter(|e| e.info.kind == "found")
        .map(|e| e.info.source)
        .collect();
    assert_eq!(sources, [Some(day.ids[0]), Some(day.ids[2])]);
}

#[test]
fn nobody_founds_a_business_when_founding_is_0() {
    let day = run(founding_world(0, 1));
    assert_eq!(founded(&day), vec![]);
    assert_eq!([day.money(0), day.money(1), day.money(2)], [50, 3, 7]);
    assert_eq!(day.count("found"), 0);
}

thread_local! {
    static FOUNDERS: std::cell::RefCell<Vec<econlab_kernel::EntityId>> = const { std::cell::RefCell::new(vec![]) };
}

/// Stands in for `business`, as for wear: draws each household's "found" stream and notes the
/// households that can pay the stake and whose draw is below 30,000.
fn install_found_probe(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(daily("run", "settlement", |tick| {
        let households: Vec<_> = tick.entity_ids().take(3).collect();
        let mut founders = vec![];
        for id in households {
            let money = tick.property(id, "money").unwrap();
            let draw = tick.random("found").for_entity(id).between(0, 99_999)?;
            if matches!(money, Value::Integer(m) if m >= STAKE) && draw < 30_000 {
                founders.push(id);
            }
        }
        FOUNDERS.with(|found| *found.borrow_mut() = founders);
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_household_founds_when_its_draw_from_the_found_stream_is_below_founding() {
    let mut partial = 0;
    for seed in 1..=12 {
        let mut manifest = founding_world(30_000, seed);
        let at = manifest
            .modules
            .iter()
            .position(|m| m.id == "business")
            .unwrap();
        manifest.modules[at] = uses("business");
        let mut modules = catalogue();
        modules.retain(|m| m.id != "business");
        modules.push(common::demand_stub(2));
        modules.push(common::money_stub());
        modules.push(module(
            "business",
            vec![Category::Ownership],
            vec![],
            vec![],
            install_found_probe,
        ));
        run_with(manifest, &modules);
        let expected = FOUNDERS.with(|found| found.borrow().clone());
        partial += i64::from(expected.len() == 1);

        let day = run(founding_world(30_000, seed));
        let owners: Vec<_> = founded(&day).into_iter().map(|made| made.0).collect();
        let wanted: Vec<_> = expected.iter().map(|id| Value::Reference(*id)).collect();
        assert_eq!(owners, wanted, "seed {seed}");
        assert_eq!(day.count("found"), expected.len(), "seed {seed}");
    }
    assert!(
        partial > 0,
        "no seed had exactly one founder: the test proves too little"
    );
}

#[test]
fn a_business_that_closes_holding_labour_gives_it_to_its_owner_and_ends_holding_none() {
    // The household offers 3 hours and the bakery hires them all; `recipe` uses 2 for a loaf and
    // 1 hour is left at settlement, where the business, holding under 1,000, closes.
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 100,
        bread: 0,
        capital: 10,
    };
    let mut manifest = common::business::offering(business_manifest(&plan, &bakery), 3);
    set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(1_000),
    );
    manifest.initial[1].values.push((
        "owner".to_string(),
        Value::Reference(common::population::id(0)).into(),
    ));
    let day = run(manifest);
    assert_eq!(day.stock(1, "bread"), 0);
    assert_eq!(day.count("close"), 1);
    assert_eq!(
        common::transfers(&day.events, 1, "close")
            .iter()
            .filter(|t| t.2 == "labour")
            .map(|t| (t.0, t.1, t.3))
            .collect::<Vec<_>>(),
        [(day.ids[1], day.ids[0], 1)]
    );
    assert_eq!(day.stock(1, "labour"), 0);
    assert_eq!(day.model.world().status(day.ids[1]), Ok(Status::Ended));
}
