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

/// Gives the labourer (entity 5) one hour of labour every day, which nobody buys.
fn install_unsold_labour(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("offer", "demographics", |tick| {
        let labourer = tick.entity_ids().nth(5).unwrap();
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
/// 5), 2 buyer A (100 money, 40 capital = 80 hours), 3 buyer B (60 money, 200 capital = 400
/// hours), 4 state, 5 labourer asking 2 and holding labour. labour_per_capital 40, invest 25,
/// liquidation 30: p = 24; A wants 1 unit, B wants 2.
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
    manifest.initial.insert(2, buyer(100, 40));
    manifest.initial.insert(3, buyer(60, 200));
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
    assert_eq!((day.money(2), day.stock(2, "capital")), (76, 41), "buyer A");
    assert_eq!(
        (day.money(3), day.stock(3, "capital")),
        (12, 202),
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
