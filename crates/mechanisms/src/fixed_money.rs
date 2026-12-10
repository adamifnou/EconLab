//! SRS 6.2's fixed monetary supply: no transaction creates or destroys money.

use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Invariant, Status, Value, ValueType, World};
use econlab_model::{Category, Module};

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
        install: |setup| {
            let property = text(setup, "property")?;
            starting_money(setup.world(), &property)?;
            setup.add_invariant(Invariant {
                name: "supply".to_string(),
                check: Box::new(move |world, changes| supply(world, changes, &property)),
            })?;
            Ok(())
        },
    }
}

/// Every type with the property must hold it as a required, mutable whole number from exactly 0,
/// and the starting money must fit in an `i64`.
fn starting_money(world: &World, property: &str) -> Result<(), Failure> {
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
    if total > i128::from(i64::MAX) {
        return Err(format!("the total of {property} is more than {}", i64::MAX).into());
    }
    Ok(())
}

/// What an entity holds; an entity whose type lacks the property always holds 0.
fn held(world: &World, id: EntityId, property: &str) -> i128 {
    match world.property(id, property) {
        Ok(Value::Integer(n)) => i128::from(n),
        _ => 0,
    }
}

fn supply(world: &World, changes: &[Change], property: &str) -> Result<(), Failure> {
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
                before: Value::Integer(was),
                ..
            } if name == property => {
                before.entry(*entity).or_insert(i128::from(*was));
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
    let total: i128 = before
        .iter()
        .map(|(id, was)| held(world, *id, property) - was)
        .sum();
    if total == 0 {
        Ok(())
    } else {
        Err(format!("the total of {property} would change by {total:+}").into())
    }
}
