//! `business` sells the capital of closing businesses to producers that sold out, at a
//! discount, when `liquidation` is set (ticket 46).

use econlab_kernel::{EntityType, Property, Status, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::population::id;
use common::{Installed, daily, market_modules, module, run_with, set_parameter, uses};

fn whole_property(name: &str, min: i64, default: i64) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(min),
            max: None,
        },
        optional: false,
        default: Value::Integer(default).into(),
        unit: None,
        mutable: true,
    }
}

/// The bakery world with a `labourer` type that asks a `wage`, and `worker` and `wage` set.
fn world() -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 8,
        bread: 0,
        capital: 10,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    for (name, value) in [
        ("worker", Value::String("labourer".to_string())),
        ("wage", Value::String("wage".to_string())),
    ] {
        set_parameter(&mut manifest, "business", name, value);
    }
    manifest.entity_types.push(EntityType {
        name: "labourer".to_string(),
        version: 1,
        properties: vec![whole_property("wage", 1, 1)],
    });
    manifest.initial.push(EntityGroup {
        entity_type: "labourer".to_string(),
        count: 1,
        values: vec![("wage".to_string(), Value::Integer(10).into())],
        stocks: vec![],
    });
    manifest
}

fn with_liquidation(mut manifest: Manifest, value: Value) -> Manifest {
    set_parameter(&mut manifest, "business", "liquidation", value);
    manifest
}

#[test]
fn liquidation_from_1_to_100_installs_with_worker_and_wage() {
    for value in [1, 30, 100] {
        let manifest = with_liquidation(world(), Value::Integer(value));
        if let Err(error) = Model::start(manifest, &market_modules()) {
            panic!("liquidation {value}: {error:?}");
        }
    }
}

#[test]
fn liquidation_outside_1_to_100_is_refused() {
    for value in [0, 101, -1] {
        let manifest = with_liquidation(world(), Value::Integer(value));
        match Model::start(manifest, &market_modules()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "business", "liquidation {value}: {reason}");
                assert!(reason.contains("liquidation"), "{value}: {reason:?}");
            }
            Err(other) => panic!("liquidation {value}: expected an install refusal, got {other:?}"),
            Ok(_) => panic!("liquidation {value} installed"),
        }
    }
}

#[test]
fn liquidation_refuses_when_worker_or_wage_is_missing_naming_each() {
    for missing in [&["worker"][..], &["wage"], &["worker", "wage"]] {
        let mut manifest = with_liquidation(world(), Value::Integer(30));
        for name in missing {
            set_parameter(&mut manifest, "business", name, Value::Null);
        }
        match Model::start(manifest, &market_modules()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "business", "{missing:?}: {reason}");
                for word in missing {
                    assert!(
                        reason.contains(word),
                        "{missing:?}: {reason:?} lacks {word:?}"
                    );
                }
            }
            Err(other) => panic!("{missing:?}: expected an install refusal, got {other:?}"),
            Ok(_) => panic!("{missing:?}: installed"),
        }
    }
}

/// Gives the labourer one hour of labour every day, which nobody buys.
fn install_unsold_labour(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("offer", "demographics", |tick| {
        let labourer = tick
            .entity_ids()
            .find(|id| tick.type_name(*id).is_ok_and(|name| name == "labourer"))
            .unwrap();
        let mut tx = tick.begin("offer", None, &[], &[])?;
        tx.add(labourer, "labour", 1)?;
        common::finish(tx)
    }));
    Ok(())
}

fn modules() -> Vec<econlab_model::Module> {
    let mut modules = market_modules();
    modules.push(module(
        "unsold_labour",
        vec![],
        vec![],
        vec![],
        install_unsold_labour,
    ));
    modules
}

/// A bakery group with this money and capital, owned by nobody, no good.
fn buyer(money: i64, capital: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "bakery".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(money).into())],
        stocks: vec![("capital".to_string(), capital)],
    }
}

/// Entities: 0 household (owner), 1 closing bakery (3 money, 10 capital, below `close_below`
/// 5), 2 buyer A (144 money, 40 capital = 80 hours), 3 buyer B (548 money, 200 capital = 400
/// hours), 4 state, 5 labourer asking 2 and holding labour. labour_per_capital 40, invest 25,
/// keep_per_hour 1, liquidation 30: p = 24; A wants 1 unit, B wants 2. Tomorrow's hiring before
/// any sale is 80 + 40 = 120 for A and 400 + 100 = 500 for B, so each holds exactly its wage
/// fund plus its purchase (144 = 120 + 24, 548 = 500 + 48). The wage fund is judged before the
/// purchase: each ends with exactly that much, a little below its new one (hiring rises).
fn closing_world() -> Manifest {
    let mut manifest = with_liquidation(world(), Value::Integer(30));
    for (name, value) in [("labour_per_capital", 40), ("close_below", 5)] {
        set_parameter(&mut manifest, "business", name, Value::Integer(value));
    }
    manifest.modules.push(uses("unsold_labour"));
    manifest.initial[1].values = vec![
        ("money".to_string(), Value::Integer(3).into()),
        ("owner".to_string(), Value::Reference(id(0)).into()),
    ];
    manifest.initial.insert(2, buyer(144, 40));
    manifest.initial.insert(3, buyer(548, 200));
    manifest.initial[5].values = vec![("wage".to_string(), Value::Integer(2).into())];
    manifest
}

#[test]
fn a_closing_business_sells_its_capital_at_30_percent_of_replacement_cost_to_sold_out_buyers() {
    let day = run_with(closing_world(), &modules());
    assert_eq!(day.model.world().status(day.ids[1]), Ok(Status::Ended));
    assert_eq!(
        day.money(0),
        3 + 24 + 48,
        "the heir gets the money and the proceeds"
    );
    assert_eq!(
        (day.money(2), day.stock(2, "capital")),
        (120, 41),
        "buyer A"
    );
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (500, 202),
        "buyer B"
    );
    assert_eq!(day.stock(1, "capital"), 0);
    assert_eq!(
        day.stock(4, "capital"),
        7,
        "the recipient gets the unsold units"
    );
    assert!(day.count("liquidate") > 0, "no liquidate event");
}

/// A bakery group holding one loaf: not sold out.
fn stocked(mut group: EntityGroup) -> EntityGroup {
    group.stocks.push(("bread".to_string(), 1));
    group
}

#[test]
fn a_buyer_holding_unsold_good_buys_nothing() {
    let mut manifest = closing_world();
    manifest.initial[2] = stocked(buyer(70, 40));
    manifest.initial[3] = stocked(buyer(60, 200));
    let day = run_with(manifest, &modules());
    assert_eq!((day.money(2), day.stock(2, "capital")), (70, 40), "buyer A");
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (60, 200),
        "buyer B"
    );
    assert_eq!(day.money(0), 3);
    assert_eq!(
        day.stock(4, "capital"),
        10,
        "all of it goes to the recipient"
    );
    assert_eq!(day.count("liquidate"), 0);
}

#[test]
fn a_business_closing_this_run_does_not_buy_from_another_closing_business() {
    let mut manifest = closing_world();
    set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(100),
    );
    let mut second = buyer(99, 10);
    second
        .values
        .push(("owner".to_string(), Value::Reference(id(0)).into()));
    manifest.initial[2] = second;
    manifest.initial[3] = buyer(548, 200);
    let day = run_with(manifest, &modules());
    let ended = |at: usize| day.model.world().status(day.ids[at]);
    assert_eq!((ended(1), ended(2)), (Ok(Status::Ended), Ok(Status::Ended)));
    assert_eq!(day.money(0), 3 + 99 + 48, "only B paid, for 2 units");
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (500, 202),
        "buyer B"
    );
    assert_eq!(day.stock(4, "capital"), 18);
}

#[test]
fn a_buyer_buys_only_what_its_money_above_its_wage_fund_covers() {
    let mut manifest = closing_world();
    manifest.initial[2] = stocked(buyer(60, 40));
    manifest.initial[3] = buyer(525, 200); // wants 2; 25 above its wage fund of 500 pays for 1
    let day = run_with(manifest, &modules());
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (501, 201),
        "buyer B"
    );
    assert_eq!((day.money(2), day.stock(2, "capital")), (60, 40), "buyer A");
    assert_eq!(day.money(0), 3 + 24);
    assert_eq!(day.stock(4, "capital"), 9);
}

#[test]
fn nothing_is_sold_when_no_worker_holds_labour() {
    let mut manifest = closing_world();
    manifest.modules.retain(|used| used.id != "unsold_labour");
    // No capital is bought; each buyer's money above its wage fund is paid out as usual.
    let day = run_with(manifest, &modules());
    assert_eq!(
        (day.money(2), day.stock(2, "capital")),
        (120, 40),
        "buyer A"
    );
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (500, 200),
        "buyer B"
    );
    assert_eq!(day.money(0), 3);
    assert_eq!(day.stock(4, "capital"), 10);
    assert_eq!(day.count("liquidate"), 0);
}

#[test]
fn two_identical_buyers_that_could_each_buy_everything_each_come_first_about_half_the_time() {
    // The closer has 1 unit; each buyer (money 600, 200 capital = 400 hours) wants 2 and can
    // pay for 4 above its wage fund of 500, so whoever is drawn first takes it. Over 1,000 seeds, a fair draw gives A the
    // unit X ~ Binomial(1000, 0.5) times. The two-sided 99.9% interval is 448..=552: the exact
    // tail P(X <= 447) = 0.000445 is under 0.0005, and P(X <= 448) = 0.000558 is over it.
    let mut first = [0; 2];
    for seed in 1..=1000 {
        let mut manifest = closing_world();
        manifest.seed = seed;
        manifest.initial[1].stocks = vec![("capital".to_string(), 1)];
        manifest.initial[2] = buyer(600, 200);
        manifest.initial[3] = buyer(600, 200);
        let day = run_with(manifest, &modules());
        match (day.stock(2, "capital"), day.stock(3, "capital")) {
            (201, 200) => first[0] += 1,
            (200, 201) => first[1] += 1,
            other => panic!("seed {seed}: capital {other:?}"),
        }
    }
    for (name, wins) in [("A", first[0]), ("B", first[1])] {
        assert!(
            (448..=552).contains(&wins),
            "buyer {name} came first {wins} times"
        );
    }
}

/// Every day moves up to 25 money from each active bakery to the household (entity 0), so
/// that bakeries go broke on different days.
fn install_drain(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("drain", "demographics", |tick| {
        let household = tick.entity_ids().next().unwrap();
        let mut tx = tick.begin("drain", None, &[], &[])?;
        let bakeries: Vec<_> = tx
            .entity_ids()
            .filter(|id| tx.type_name(*id).is_ok_and(|name| name == "bakery"))
            .filter(|id| tx.status(*id) == Ok(Status::Active))
            .collect();
        for id in bakeries {
            let Ok(Value::Integer(money)) = tx.property(id, "money") else {
                panic!("money")
            };
            let Ok(Value::Integer(held)) = tx.property(household, "money") else {
                panic!("money")
            };
            let taken = money.min(25);
            tx.set_property(id, "money", Value::Integer(money - taken))?;
            tx.set_property(household, "money", Value::Integer(held + taken))?;
        }
        common::finish(tx)
    }));
    Ok(())
}

/// The labourer is the last entity; the bakeries run from entity 1 to 12.
fn install_labour_to_the_last(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("offer", "demographics", |tick| {
        let labourer = tick.entity_ids().last().unwrap();
        let mut tx = tick.begin("offer", None, &[], &[])?;
        tx.add(labourer, "labour", 1)?;
        common::finish(tx)
    }));
    Ok(())
}

fn village_modules() -> Vec<econlab_model::Module> {
    let mut modules = market_modules();
    modules.push(module("drain", vec![], vec![], vec![], install_drain));
    modules.push(module(
        "unsold_labour",
        vec![],
        vec![],
        vec![],
        install_labour_to_the_last,
    ));
    modules
}

/// Twelve bakeries with money 30, 50, ... 250 and capital 5 to 16, drained 25 a day, closing
/// below 40: they go broke on different days, and the others buy their capital.
fn draining_village(seed: u64) -> Manifest {
    let mut manifest = with_liquidation(world(), Value::Integer(30));
    set_parameter(&mut manifest, "business", "close_below", Value::Integer(40));
    set_parameter(
        &mut manifest,
        "business",
        "labour_per_capital",
        Value::Integer(4),
    );
    manifest.seed = seed;
    manifest.modules.push(uses("drain"));
    manifest.modules.push(uses("unsold_labour"));
    let household = manifest.initial.remove(0);
    let state = manifest.initial.remove(1);
    let labourer = manifest.initial.remove(1);
    manifest.initial = vec![household];
    for i in 0..12 {
        let mut bakery = buyer(30 + 20 * i, 5 + i);
        if i % 2 == 0 {
            bakery
                .values
                .push(("owner".to_string(), Value::Reference(id(0)).into()));
        }
        manifest.initial.push(bakery);
    }
    manifest.initial.push(state);
    manifest.initial.push(labourer);
    let last = manifest.initial.len() - 1;
    manifest.initial[last].values = vec![("wage".to_string(), Value::Integer(2).into())];
    manifest
}

/// Per entity: money, capital and status, then the day's events.
fn observed(model: &mut Model) -> (Vec<String>, String, i64, i64) {
    let world = model.world();
    let (mut money, mut capital) = (0, 0);
    let state = world
        .entity_ids()
        .map(|id| {
            let held = match world.property(id, "money") {
                Ok(Value::Integer(held)) => held,
                _ => 0,
            };
            assert!(held >= 0, "entity {id:?} holds {held}");
            let units = world.stock(id, "capital").unwrap();
            (money, capital) = (money + held, capital + units);
            format!("{held} {units} {:?}", world.status(id))
        })
        .collect();
    (state, format!("{:?}", model.take_events()), money, capital)
}

const VILLAGE_DAYS: u64 = 12;

fn straight(seed: u64) -> Vec<(Vec<String>, String, i64, i64)> {
    let mut model = Model::start(draining_village(seed), &village_modules()).unwrap();
    (1..=VILLAGE_DAYS)
        .map(|_| {
            model.step().unwrap();
            observed(&mut model)
        })
        .collect()
}

#[test]
fn liquidating_village_conserves_money_and_capital_and_repeats_and_resumes() {
    let days = straight(7);
    let (money, capital) = (days[0].2, days[0].3);
    let sales: usize = days.iter().map(|d| d.1.matches("liquidate").count()).sum();
    assert!(sales > 0, "no liquidate event in {VILLAGE_DAYS} days");
    assert!(
        days.iter().all(|d| (d.2, d.3) == (money, capital)),
        "conservation"
    );
    assert_eq!(money, 12 * 30 + 20 * 66, "money in the world");
    assert_eq!(capital, (5..17).sum::<i64>(), "capital in the world");
    assert_eq!(days, straight(7), "same seed");

    let mut model = Model::start(draining_village(7), &village_modules()).unwrap();
    for _ in 0..VILLAGE_DAYS / 2 {
        model.step().unwrap();
    }
    let text = model.save().unwrap();
    let mut resumed = Model::load(&text, &village_modules()).unwrap();
    for day in VILLAGE_DAYS / 2..VILLAGE_DAYS {
        resumed.step().unwrap();
        assert_eq!(
            observed(&mut resumed),
            days[day as usize],
            "day {}",
            day + 1
        );
    }
}

#[test]
fn the_description_names_liquidation_the_recipient_and_the_liquidation_stream() {
    let module = econlab_mechanisms::catalogue()
        .into_iter()
        .find(|module| module.id == "business")
        .unwrap();
    let description = &module.description;
    assert!(
        description.constraints.contains("liquidation"),
        "{}",
        description.constraints
    );
    assert!(
        description.constraints.contains("unsold"),
        "{}",
        description.constraints
    );
    assert!(
        description.randomness.contains("`liquidation`"),
        "{}",
        description.randomness
    );
}

#[test]
fn a_buyer_spends_only_money_above_what_tomorrows_hiring_needs() {
    // A holds 119, one short of its wage fund of 120 (keep_per_hour 1 times hiring 120), though
    // that pays for 4 units at 24: it buys nothing. B holds 547, 47 above its wage fund of 500,
    // enough for 1 unit of the 2 it wants.
    let mut manifest = closing_world();
    manifest.initial[2] = buyer(119, 40);
    manifest.initial[3] = buyer(547, 200);
    let day = run_with(manifest, &modules());
    assert_eq!(
        (day.money(2), day.stock(2, "capital")),
        (119, 40),
        "buyer A"
    );
    assert_eq!(day.stock(3, "capital"), 201, "buyer B buys 1 unit");
    assert!(
        day.money(3) >= 500,
        "buyer B keeps at least its wage fund from before the purchase: {}",
        day.money(3)
    );
    assert_eq!(day.money(0), 3 + 24);
    assert_eq!(day.stock(4, "capital"), 9);
}

/// A closing bakery group: little money, this much capital, owned by the household.
fn closer(capital: i64) -> EntityGroup {
    let mut group = buyer(3, capital);
    group
        .values
        .push(("owner".to_string(), Value::Reference(id(0)).into()));
    group
}

#[test]
fn a_buyer_that_falls_below_close_below_by_buying_is_not_closed_this_run_but_may_be_next() {
    // A holds 144 and ends the run with 120, under `close_below` 130, but it was above it when
    // closures were decided.
    let mut manifest = closing_world();
    set_parameter(
        &mut manifest,
        "business",
        "close_below",
        Value::Integer(130),
    );
    let mut day = run_with(manifest, &modules());
    assert_eq!(day.money(2), 120);
    assert_eq!(day.model.world().status(day.ids[2]), Ok(Status::Active));
    day.model.step().unwrap();
    assert_eq!(day.model.world().status(day.ids[2]), Ok(Status::Ended));
}

/// Two closing sellers with 10 units each, and one buyer (entity 2) with this much money, a
/// want of 2 units and a wage fund of 500; the sale price is 24. Returns the buyer's capital.
fn bought_from_two_sellers(money: i64) -> i64 {
    let mut manifest = closing_world();
    manifest.initial[1] = closer(10);
    manifest.initial[2] = closer(10);
    manifest.initial[3] = buyer(money, 200);
    let day = run_with(manifest, &modules());
    day.stock(3, "capital")
}

#[test]
fn a_buyer_buys_its_want_in_total_across_sellers_not_from_each() {
    assert_eq!(bought_from_two_sellers(5_000), 202);
}

#[test]
fn a_buyers_spendable_money_is_used_up_across_sellers() {
    // 530 is 30 above its wage fund: one unit at 24, with 6 left, though it wants 2.
    assert_eq!(bought_from_two_sellers(530), 201);
}

/// The buyer (entity 2 to 5) that holds the 1 unit of capital sold by a bakery that closes, with
/// four identical buyers; with `earlier`, another closing bakery with no capital is added at
/// entity 6, after the buyers and before the state and the labourer, so that the seller and the
/// buyers keep their ids.
fn who_got_it(seed: u64, earlier: bool) -> Vec<i64> {
    let mut manifest = closing_world();
    manifest.seed = seed;
    manifest.initial[1].stocks = vec![("capital".to_string(), 1)];
    for at in 2..6 {
        let group = buyer(600, 200);
        if at < 4 {
            manifest.initial[at] = group;
        } else {
            manifest.initial.insert(at, group);
        }
    }
    if earlier {
        let mut other = closer(1);
        other.stocks.clear();
        manifest.initial.insert(6, other);
    }
    let day = run_with(manifest, &modules());
    (2..6).map(|at| day.stock(at, "capital")).collect()
}

#[test]
fn the_order_of_buyers_for_a_seller_does_not_depend_on_another_seller_closing_this_run() {
    for seed in 1..=50 {
        assert_eq!(
            who_got_it(seed, true),
            who_got_it(seed, false),
            "seed {seed}"
        );
    }
}
