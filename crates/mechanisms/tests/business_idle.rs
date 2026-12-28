//! `business` closes a business that cannot pay one hour of the lowest posted wage, after
//! `idle_days` days in a row (ticket 47).

use econlab_kernel::{EntityType, Property, Status, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::population::id;
use common::{Installed, daily, market_modules, module, set_parameter, uses};

/// Gives each labourer one hour of labour every day, which nobody buys: no module here lets
/// labourers sell it, so it stays unsold when `business` runs.
fn install_unsold_labour(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("offer", "demographics", |tick| {
        let ids: Vec<_> = tick.entity_ids().skip(3).collect();
        let mut tx = tick.begin("offer", None, &[], &[])?;
        for id in ids {
            tx.add(id, "labour", 1)?;
        }
        common::finish(tx)
    }));
    Ok(())
}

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

/// The bakery (entity 1) holds 8 money, no bread and 10 capital, and is owned by the household
/// (entity 0); the state is entity 2; two labourers (entities 3, 4) ask 10 and 12.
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
    manifest.modules.push(uses("unsold_labour"));
    for (name, value) in [
        ("worker", Value::String("labourer".to_string())),
        ("wage", Value::String("wage".to_string())),
        ("idle", Value::String("idle".to_string())),
        ("idle_days", Value::Integer(3)),
    ] {
        set_parameter(&mut manifest, "business", name, value);
    }
    manifest.entity_types[1]
        .properties
        .push(whole_property("idle", 0, 0));
    manifest.initial[1]
        .values
        .push(("owner".to_string(), Value::Reference(id(0)).into()));
    manifest.entity_types.push(EntityType {
        name: "labourer".to_string(),
        version: 1,
        properties: vec![whole_property("wage", 1, 1)],
    });
    for wage in [10, 12] {
        manifest.initial.push(EntityGroup {
            entity_type: "labourer".to_string(),
            count: 1,
            values: vec![("wage".to_string(), Value::Integer(wage).into())],
            stocks: vec![],
        });
    }
    manifest
}

#[test]
fn a_business_that_cannot_pay_the_lowest_wage_for_idle_days_in_a_row_closes_and_passes_on_all_it_holds()
 {
    let mut modules = market_modules();
    modules.push(module(
        "unsold_labour",
        vec![],
        vec![],
        vec![],
        install_unsold_labour,
    ));
    let mut model = Model::start(world(), &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (household, bakery, state) = (ids[0], ids[1], ids[2]);

    for day in 1..=3 {
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(bakery, "idle"),
            Ok(Value::Integer(day)),
            "day {day}"
        );
        let status = if day < 3 { Status::Active } else { Status::Ended };
        assert_eq!(world.status(bakery), Ok(status), "day {day}");
    }
    let world = model.world();
    assert_eq!(world.property(household, "money"), Ok(Value::Integer(8)));
    assert_eq!(world.property(bakery, "money"), Ok(Value::Integer(0)));
    assert_eq!(world.stock(state, "capital"), Ok(10));
    assert_eq!(world.stock(bakery, "capital"), Ok(0));
}
