//! What modules check at install, since the compiler cannot.

use econlab_kernel::{ValueType, World};

use crate::Failure;

/// The type exists, and each `used` property is a required whole number from 0 or more. Each
/// one in `set` must also be mutable and uncapped, since the module writes to it.
pub(crate) fn entity_type(
    world: &World,
    name: &str,
    used: &[&str],
    set: &[&str],
) -> Result<(), Failure> {
    let Some(found) = world.entity_type(name) else {
        return Err(format!("type {name} does not exist").into());
    };
    for property in used {
        let Some(found) = found.properties.iter().find(|p| p.name == *property) else {
            return Err(format!("type {name} has no property {property}").into());
        };
        let cause = match found.value_type {
            _ if found.optional => Some("is optional"),
            ValueType::Integer { min: None, .. } => Some("has no minimum"),
            ValueType::Integer { min: Some(min), .. } if min < 0 => Some("has a minimum below 0"),
            ValueType::Integer { .. } => None,
            _ => Some("is not a whole number"),
        };
        let cause = cause.or_else(|| match found.value_type {
            _ if !set.contains(property) => None,
            _ if !found.mutable => Some("is immutable"),
            ValueType::Integer { max: Some(_), .. } => Some("has a maximum"),
            _ => None,
        });
        if let Some(cause) = cause {
            return Err(format!("property {property} of type {name} {cause}").into());
        }
    }
    Ok(())
}

pub(crate) fn resource(world: &World, name: &str) -> Result<(), Failure> {
    match world.resource(name) {
        Some(_) => Ok(()),
        None => Err(format!("resource {name} does not exist").into()),
    }
}

/// Two parameters of a module must name different things: `kind` is "type" or "resource".
pub(crate) fn different(
    kind: &str,
    (first, first_name): (&str, &str),
    (second, second_name): (&str, &str),
) -> Result<(), Failure> {
    if first_name == second_name {
        return Err(
            format!("parameters {first} and {second} both name {kind} {first_name}").into(),
        );
    }
    Ok(())
}

/// The resource exists and can be handed from one entity to another.
pub(crate) fn transferable(world: &World, name: &str) -> Result<(), Failure> {
    resource(world, name)?;
    match world.resource(name) {
        Some(found) if !found.transferable => {
            Err(format!("resource {name} is not transferable").into())
        }
        _ => Ok(()),
    }
}

/// The resource exists and can be turned into another.
pub(crate) fn transformable(world: &World, name: &str) -> Result<(), Failure> {
    resource(world, name)?;
    match world.resource(name) {
        Some(found) if !found.transformable => {
            Err(format!("resource {name} is not transformable").into())
        }
        _ => Ok(()),
    }
}
