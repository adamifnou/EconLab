//! SRS 6.2's fixed monetary supply: no transaction creates or destroys money.

use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Invariant, Status, Value, ValueType, World};
use econlab_model::{Category, Description, Module, Setup};

use crate::{Failure, check, interface, text, text_parameter};

pub(crate) fn module() -> Module {
    Module {
        id: "fixed_money".to_string(),
        version: 1,
        categories: vec![Category::Finance],
        provides: vec![interface("money", 1)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![text_parameter("property")],
        description: Description {
            inputs: "The named money property on every type that holds it.".to_string(),
            outputs: "No change to money; it adds a guard and a check on the supply.".to_string(),
            constraints: "No transaction may create or destroy money, create a debt, or end an entity that holds money; rules may read money but not change it.".to_string(),
            information: "The money property of every entity, checked after each transaction.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if no type has the property, it is not a required mutable whole number (a declared minimum must be exactly 0), or the total exceeds the largest whole number. A transaction that changes the supply or makes a debt is refused, which stops the run with an error.".to_string(),
            rule: "The money supply is fixed: money moves between holders but its total never changes, and no holder may go below zero.".to_string(),
            source: "Conservation of money in exchange with no debt, as in Dragulescu & Yakovenko 2000, Statistical mechanics of money (Eur. Phys. J. B 17); the implementation is EconLab's own.".to_string(),
            ..Default::default()
        },
        repeatable: false,
        install: |setup| {
            let property = text(setup, "property")?;
            starting_money(setup.world(), &property)?;
            guard(setup, &property);
            setup.add_invariant(Invariant {
                name: "supply".to_string(),
                check: Box::new(move |world, changes| supply(world, changes, &property)),
            })?;
            Ok(())
        },
    }
}

/// Every type with the property must hold it as a required, mutable whole number from exactly 0,
/// and the starting money must fit in an `i64`. Returns that total.
pub(crate) fn starting_money(world: &World, property: &str) -> Result<i64, Failure> {
    let mut found = false;
    for entity_type in world.entity_types() {
        let Some(declared) = entity_type.properties.iter().find(|p| p.name == property) else {
            continue;
        };
        found = true;
        let name = &entity_type.name;
        check::entity_type(world, name, &[property], &[property])?;
        if matches!(declared.value_type, ValueType::Integer { min: Some(min), .. } if min != 0) {
            return Err(format!("property {property} of type {name} has a minimum above 0").into());
        }
    }
    if !found {
        return Err(format!("no type has the property {property}").into());
    }
    let total: i128 = world.entity_ids().map(|id| held(world, id, property)).sum();
    i64::try_from(total)
        .map_err(|_| format!("the total of {property} is more than {}", i64::MAX).into())
}

/// Rules may read money but never change it, on every type that holds it.
pub(crate) fn guard(setup: &mut Setup<'_>, property: &str) {
    let types: Vec<String> = setup
        .world()
        .entity_types()
        .filter(|t| t.properties.iter().any(|p| p.name == property))
        .map(|t| t.name.clone())
        .collect();
    for name in types {
        setup.guard(&name, property);
    }
}

/// A value as money: whole numbers count as themselves, anything else (null) as 0.
pub(crate) fn amount(value: &Value) -> i128 {
    match value {
        Value::Integer(n) => i128::from(*n),
        _ => 0,
    }
}

/// What an entity holds; an entity whose type lacks the property always holds 0.
fn held(world: &World, id: EntityId, property: &str) -> i128 {
    world
        .property(id, property)
        .map_or(0, |value| amount(&value))
}

/// How much money a transaction creates (or destroys, if negative) over the whole world. Refuses
/// debts, and an ended entity that still holds money.
pub(crate) fn net_change(
    world: &World,
    changes: &[Change],
    property: &str,
) -> Result<i128, Failure> {
    // Money each touched entity held before the transaction.
    let mut before: BTreeMap<EntityId, i128> = BTreeMap::new();
    for change in changes {
        match change {
            Change::Created { entity } => {
                before.insert(*entity, 0);
            }
            Change::Property {
                entity,
                name,
                before: was,
                ..
            } if name == property => {
                before.entry(*entity).or_insert(amount(was));
            }
            Change::Status {
                entity,
                after: Status::Ended,
                ..
            } => {
                let money = held(world, *entity, property);
                if money != 0 {
                    return Err(
                        format!("{entity:?} is ended while holding {money} of {property}").into(),
                    );
                }
            }
            _ => {}
        }
    }
    let mut total = 0;
    for (id, was) in &before {
        let now = held(world, *id, property);
        if now < 0 {
            return Err(format!("{id:?} would hold {now} of {property}, which is a debt").into());
        }
        total += now - was;
    }
    Ok(total)
}

fn supply(world: &World, changes: &[Change], property: &str) -> Result<(), Failure> {
    match net_change(world, changes, property)? {
        0 => Ok(()),
        total => Err(format!("the total of {property} would change by {total:+}").into()),
    }
}
