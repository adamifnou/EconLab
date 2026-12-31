//! The module `double_auction`: a trader created after install trades (ticket 76).

use econlab_kernel::{
    Change, EntityId, Property, Resource, ResourceNature, Status, Value, ValueType,
};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Model, Module, Setup};

mod common;
use common::double_auction::{all_money, buyers, manifest, one_tick, run_ticks, sellers, trades};
use common::population::{home, person, row, spec};
use common::{Installed, daily, finish, market_modules, module, number, of_type, uses};

fn install_newcomer(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("newcomer", "demographics", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("newcomer", None, &[], &[])?;
            let seller =
                tx.create_entity("seller", &[("limits", Value::String("50".to_string()))])?;
            tx.set_status(seller, Status::Active)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// A module that creates one seller with a single unit of cost 50 on day 2.
fn newcomer() -> Module {
    module("newcomer", vec![], vec![], vec![], install_newcomer)
}

#[test]
fn a_seller_created_after_install_with_valid_limits_trades_from_the_next_period() {
    // Only a buyer (value 150) at the start: with no seller, nothing can trade. The newcomer
    // (cost 50) is created on day 2 before allocation, so it trades on days 2 and 3, each at 100:
    // surplus is 50 each period (it resets) and money accumulates.
    let mut manifest = manifest(&[buyers(1, "150", 1000)], "zi_unconstrained", 100, 100);
    manifest.modules.insert(0, uses("newcomer"));
    let mut modules = catalogue();
    modules.push(newcomer());
    let mut model = Model::start(manifest, &modules).expect("starts");
    assert!(of_type(model.world(), "seller").is_empty());

    let (_, error) = model.step_days(1);
    assert_eq!(error, None);
    assert!(of_type(model.world(), "seller").is_empty());
    let buyer = of_type(model.world(), "buyer")[0];
    assert_eq!(number(model.world(), buyer, "money"), 1000);
    let (_, error) = model.step_days(2);
    assert_eq!(error, None);

    let sellers = of_type(model.world(), "seller");
    assert_eq!(sellers.len(), 1);
    let seller = sellers[0];
    assert_eq!(model.world().status(seller), Ok(Status::Active));
    assert_eq!(
        number(model.world(), seller, "surplus"),
        50,
        "the newcomer's surplus"
    );
    assert_eq!(
        number(model.world(), seller, "money"),
        200,
        "the newcomer's money"
    );
    assert_eq!(
        number(model.world(), buyer, "surplus"),
        50,
        "the buyer's surplus"
    );
    assert_eq!(
        number(model.world(), buyer, "money"),
        800,
        "the buyer's money"
    );
}

// ---- bad limits and closing ----

fn plant_bad(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("newcomer", "demographics", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("newcomer", None, &[], &[])?;
            let seller = tx.create_entity("seller", &[("limits", Value::String("5x".into()))])?;
            tx.set_status(seller, Status::Active)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

fn close_seller(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("closer", "demographics", |tick| {
        if tick.number() == 3 {
            let seller = tick
                .entity_ids()
                .find(|id| tick.type_name(*id) == Ok("seller"))
                .unwrap();
            let mut tx = tick.begin("closer", None, &[], &[])?;
            tx.set_status(seller, Status::Inactive)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_newcomer_whose_limits_do_not_parse_stops_the_run_naming_it() {
    let mut manifest = manifest(&[buyers(1, "150", 1000)], "zi_unconstrained", 100, 100);
    manifest.modules.insert(0, uses("bad_newcomer"));
    let mut modules = catalogue();
    modules.push(module("bad_newcomer", vec![], vec![], vec![], plant_bad));
    let mut model = Model::start(manifest, &modules).expect("starts");

    let (_, error) = model.step_days(3);

    let error = error.expect("the run stops");
    let newcomer = format!("{:?}", of_type(model.world(), "seller")[0]);
    assert!(error.contains(&newcomer), "{error}");
    assert!(error.contains("5x"), "{error}");
}

#[test]
fn a_trader_that_closes_stops_trading() {
    let groups = [buyers(1, "150 150 150 150 150", 1000), sellers(1, "50", 0)];
    let mut manifest = manifest(&groups, "zi_unconstrained", 100, 100);
    manifest.modules.insert(0, uses("closer"));
    let mut modules = catalogue();
    modules.push(module("closer", vec![], vec![], vec![], close_seller));
    let mut model = Model::start(manifest, &modules).expect("starts");

    let before = trades(&run_ticks(&mut model, 2));
    assert_eq!(before.len(), 2);
    let seller = of_type(model.world(), "seller")[0];
    assert_eq!(number(model.world(), seller, "money"), 200);

    let mut after = vec![];
    for _ in 0..3 {
        after.extend(one_tick(&mut model).expect("the run continues"));
    }
    assert_ne!(model.world().status(seller), Ok(Status::Active));
    assert!(trades(&after).is_empty());
    assert_eq!(number(model.world(), seller, "money"), 200);
}

// ---- babies made by population sell ----

fn text_property(name: &str, default: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::String,
        optional: false,
        default: Value::String(default.to_string()).into(),
        unit: None,
        mutable: false,
    }
}

fn whole_property(name: &str, min: Option<i64>) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min, max: None },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// Thirty adults in ten households, whose babies (made by `population`) are the sellers: each
/// has one unit of cost 50. The state, with plenty of money, is the one buyer.
fn babies_sell(seed: u64) -> econlab_model::Manifest {
    let mut world = spec();
    world.seed = seed;
    world.money = true;
    world.rows = vec![row(0, 0, 0, 2, 0), row(20, 30_000, 0, 3, 8)];
    world.homes = vec![home(101, 7); 10];
    world.people = (0..30)
        .map(|n| person(if n % 3 == 2 { -7_000 } else { -9_000 }, Some(n / 3)))
        .collect();
    world.state = home(1_000_000_000, 0);
    let mut manifest = world.manifest();
    let mut auction = uses("double_auction");
    auction.parameters = [
        ("buyer", Value::String("state".to_string())),
        ("seller", Value::String("person".to_string())),
        ("units", Value::String("units".to_string())),
        ("money", Value::String("money".to_string())),
        ("limits", Value::String("limits".to_string())),
        ("surplus", Value::String("surplus".to_string())),
        ("rule", Value::Enumeration("zi_unconstrained".to_string())),
        ("lowest", Value::Integer(100)),
        ("highest", Value::Integer(100)),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .to_vec();
    manifest.modules.push(uses("money_stub"));
    manifest.modules.push(auction);
    manifest
        .absent
        .retain(|c| !matches!(c, Category::Finance | Category::Allocation));
    manifest.resources.push(Resource {
        name: "units".to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: false,
        transferable: true,
        location_dependent: false,
    });
    for kind in &mut manifest.entity_types {
        match kind.name.as_str() {
            "person" => kind.properties.extend([
                whole_property("money", Some(0)),
                text_property("limits", "50"),
                whole_property("surplus", None),
            ]),
            "state" => kind.properties.extend([
                text_property("limits", &"150 ".repeat(200)),
                whole_property("surplus", None),
            ]),
            _ => {}
        }
    }
    for group in &mut manifest.initial {
        if group.entity_type == "state" {
            group.values.push((
                "limits".to_string(),
                Value::String("150 ".repeat(200).trim_end().to_string()).into(),
            ));
        }
    }
    manifest
}

/// 400 days, ticking one by one: every day's events, keeping total money fixed.
fn run_babies(seed: u64) -> (Model, Vec<String>) {
    let mut model = Model::start(babies_sell(seed), &market_modules()).expect("starts");
    let total = all_money(&model);
    let mut events = vec![];
    for day in 1..=400 {
        let Ok(day_events) = one_tick(&mut model) else {
            panic!("day {day} fails");
        };
        assert_eq!(all_money(&model), total, "money on day {day}");
        // Units dealt at open are traded or removed at close; none are left held.
        let world = model.world();
        for id in world.entity_ids() {
            assert_eq!(world.stock(id, "units"), Ok(0), "{id:?} on day {day}");
        }
        let dealt: i64 = day_events
            .iter()
            .flat_map(|event| event.changes.iter())
            .map(|change| match change {
                Change::Added {
                    resource, amount, ..
                } if resource == "units" => *amount,
                _ => 0,
            })
            .sum();
        let traded = trades(&day_events).len() as i64;
        assert!(0 < traded && traded <= dealt, "units on day {day}");
        events.extend(day_events.iter().map(|event| format!("{event:?}")));
    }
    (model, events)
}

#[test]
fn babies_made_by_population_trade_conserving_money_and_deterministically() {
    let (model, events) = run_babies(3);
    let world = model.world();
    let babies: Vec<EntityId> = world
        .entity_ids()
        .filter(|id| world.type_name(*id) == Ok("person") && world.created_at(*id).unwrap() > 0)
        .collect();
    assert!(!babies.is_empty());
    let sold = babies
        .iter()
        .filter(|baby| matches!(world.property(**baby, "money"), Ok(Value::Integer(n)) if n > 0))
        .count();
    assert!(sold > 0, "a baby has been paid");

    let (_, again) = run_babies(3);
    assert_eq!(events, again);
}
