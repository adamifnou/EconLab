//! The `snapshot` module copies a property into another on each period's first tick (ticket 77).

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Model, Module};

mod common;
use common::population::id;
use common::search::world;

fn whole(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// Each day, after `planning`, sets firm 1's price to 7 times the tick number.
fn reprice() -> Module {
    common::module("reprice", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("reprice", "production", |tick| {
            let price = 7 * tick.number() as i64;
            let mut tx = tick.begin("reprice", None, &[], &[])?;
            tx.set_property(id(1), "price", Value::Integer(price))?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

fn price_start(model: &Model) -> Value {
    model.world().property(id(1), "price_start").unwrap()
}

#[test]
fn snapshot_copies_a_property_on_each_periods_first_tick_and_keeps_it_for_the_period() {
    let mut manifest = world(0, &[(50, 1)], 1, false);
    manifest.entity_types[0]
        .properties
        .extend([whole("price"), whole("price_start")]);
    manifest.initial[1]
        .values
        .push(("price".to_string(), Value::Integer(5).into()));
    let mut snapshot = common::uses("snapshot");
    snapshot.parameters = [
        ("type", "firm"),
        ("from", "price"),
        ("to", "price_start"),
        ("every", "month"),
    ]
    .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
    .to_vec();
    manifest.modules = vec![snapshot, common::uses("reprice")];
    manifest.absent = common::ALL_CATEGORIES.to_vec();
    let mut modules = catalogue();
    modules.push(reprice());
    let mut model = Model::start(manifest, &modules).unwrap();

    // Month 1 (ticks 1 to 21): the first tick copies the starting price, before `reprice` runs.
    assert_eq!(model.step_days(21).1, None);
    assert_eq!(price_start(&model), Value::Integer(5));
    assert_eq!(
        model.world().property(id(1), "price").unwrap(),
        Value::Integer(7 * 21)
    );

    // Month 2's first tick copies the price month 1 ended on.
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(price_start(&model), Value::Integer(7 * 21));
    assert_eq!(model.step_days(20).1, None);
    assert_eq!(price_start(&model), Value::Integer(7 * 21));
}
