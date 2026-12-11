//! Businesses that plan their hiring from the capital they hold.

use econlab_kernel::{Process, Tick, ValueType};
use econlab_model::{Category, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, commit, daily, interface, set_whole, text, text_parameter, whole,
    whole_parameter,
};

/// A whole number from 0 to `max`, with no default.
fn bounded(name: &str, max: i64) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(max),
        },
        ..whole_parameter(name, 0, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "business".to_string(),
        version: 1,
        categories: vec![Category::Ownership],
        provides: vec![],
        requires: vec![
            interface("money", 1),
            interface("production", 1),
            interface("allocation", 1),
        ],
        conflicts: vec![],
        parameters: vec![
            text_parameter("producer"),
            text_parameter("owner"),
            text_parameter("recipient"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("capital"),
            text_parameter("money"),
            whole_parameter("hours_per_capital", 1, None),
            whole_parameter("labour_per_capital", 1, None),
            bounded("invest", 100),
            bounded("wear", 100_000),
            whole_parameter("keep_per_hour", 0, None),
            whole_parameter("close_below", 0, None),
            whole_parameter("stake", 1, None),
            bounded("founding", 100_000),
            text_parameter("every"),
        ],
        install: |setup| {
            let producer = text(setup, "producer")?;
            let (good, capital) = (text(setup, "good")?, text(setup, "capital")?);
            let labour = text(setup, "labour")?;
            let wear = whole(setup, "wear")?;
            let every = text(setup, "every")?;
            let (wear_producer, wear_capital) = (producer.clone(), capital.clone());
            let build_producer = producer.clone();
            let build_capital = capital.clone();
            let hours_per_capital = whole(setup, "hours_per_capital")?;
            let labour_per_capital = whole(setup, "labour_per_capital")?;
            let invest = whole(setup, "invest")?;
            setup.add_process(daily("build", "planning", move |tick| {
                build(
                    tick,
                    (&build_producer, &labour, &build_capital),
                    (hours_per_capital, labour_per_capital),
                )
            }));
            // The last tick of each period is the one whose number is a multiple of its length.
            setup.add_process(Process {
                name: "run".to_string(),
                phase: "settlement".to_string(),
                every,
                offset: 0,
                run: Box::new(move |tick| run(tick, &wear_producer, &wear_capital, wear)),
            });
            setup.add_process(daily("plan", "policy", move |tick| {
                plan(
                    tick,
                    (&producer, &good, &capital),
                    (hours_per_capital, labour_per_capital, invest),
                )
            }));
            Ok(())
        },
    }
}

/// Each business hires to its capacity, and above it by `invest`% (at least `labour_per_capital`)
/// when it sold out. Capacity is its capital times `hours_per_capital`.
fn plan(
    tick: &mut Tick<'_>,
    (producer, good, capital): (&str, &str, &str),
    (hours_per_capital, labour_per_capital, invest): (i64, i64, i64),
) -> Result<(), Failure> {
    let mut tx = tick.begin("plan", None, &[], &[])?;
    for id in active(&tx, producer) {
        let capacity = tx
            .stock(id, capital)?
            .checked_mul(hours_per_capital)
            .ok_or(OVERFLOW)?;
        let mut hiring = capacity;
        if tx.stock(id, good)? == 0 {
            let more = i64::try_from(i128::from(capacity) * i128::from(invest) / 100)?;
            hiring = capacity
                .checked_add(more.max(labour_per_capital))
                .ok_or(OVERFLOW)?;
        }
        set_whole(&mut tx, id, "hiring", hiring)?;
    }
    commit(tx)
}

/// Of the labour each business holds, what is above its capacity becomes capital, in whole
/// units of `labour_per_capital`.
fn build(
    tick: &mut Tick<'_>,
    (producer, labour, capital): (&str, &str, &str),
    (hours_per_capital, labour_per_capital): (i64, i64),
) -> Result<(), Failure> {
    let mut tx = tick.begin("build", None, &[], &[])?;
    for id in active(&tx, producer) {
        let capacity = tx
            .stock(id, capital)?
            .checked_mul(hours_per_capital)
            .ok_or(OVERFLOW)?;
        let units = (tx.stock(id, labour)? - capacity).max(0) / labour_per_capital;
        if units > 0 {
            let used = units.checked_mul(labour_per_capital).ok_or(OVERFLOW)?;
            tx.transform(id, &[(labour, used)], &[(capital, units)])?;
        }
    }
    commit(tx)
}

/// One run. Wear: each unit of capital wears out if its draw from the business's `wear` stream
/// is below `wear`. shortcut: one draw per unit, so the cost grows with the capital held.
fn run(tick: &mut Tick<'_>, producer: &str, capital: &str, wear: i64) -> Result<(), Failure> {
    if wear == 0 {
        return Ok(());
    }
    for id in active(tick, producer) {
        let held = tick.stock(id, capital)?;
        let mut worn = 0;
        if wear >= 100_000 {
            worn = held;
        } else {
            let mut draws = tick.random("wear").for_entity(id);
            for _ in 0..held {
                worn += i64::from(draws.between(0, 99_999)? < wear);
            }
        }
        if worn > 0 {
            let mut tx = tick.begin("wear", Some(id), &[], &[])?;
            tx.remove(id, capital, worn)?;
            commit(tx)?;
        }
    }
    Ok(())
}
