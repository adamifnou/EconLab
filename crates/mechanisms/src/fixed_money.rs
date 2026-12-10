//! SRS 6.2's fixed monetary supply: no transaction creates or destroys money.

use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Invariant, Status, Value, World};
use econlab_model::{Category, Module};

use crate::{interface, text, text_parameter};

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
            setup.add_invariant(Invariant {
                name: "supply".to_string(),
                check: Box::new(move |world, changes| supply(world, changes, &property)),
            })?;
            Ok(())
        },
    }
}

/// What an entity holds; an entity whose type lacks the property always holds 0.
fn held(world: &World, id: EntityId, property: &str) -> i128 {
    match world.property(id, property) {
        Ok(Value::Integer(n)) => i128::from(n),
        _ => 0,
    }
}

fn supply(
    world: &World,
    changes: &[Change],
    property: &str,
) -> Result<(), Box<dyn std::error::Error>> {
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
