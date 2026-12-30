//! What modules check at install, since the compiler cannot.

use econlab_kernel::{Property, Resource, ValueType, World};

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

/// The property, already a whole number with a minimum, has a minimum of exactly `want`.
pub(crate) fn minimum(world: &World, name: &str, property: &str, want: i64) -> Result<(), Failure> {
    match found(world, name, property)?.value_type {
        ValueType::Integer { min: Some(min), .. } if min != want => Err(format!(
            "property {property} of type {name} has a minimum other than {want}"
        )
        .into()),
        _ => Ok(()),
    }
}

/// The property, already a whole number, has a minimum of `want` or more.
pub(crate) fn at_least(
    world: &World,
    name: &str,
    property: &str,
    want: i64,
) -> Result<(), Failure> {
    match found(world, name, property)?.value_type {
        ValueType::Integer { min: Some(min), .. } if min >= want => Ok(()),
        _ => Err(format!("property {property} of type {name} has a minimum below {want}").into()),
    }
}

/// The property, already a whole number, has a maximum of at most `limit`.
pub(crate) fn maximum(
    world: &World,
    name: &str,
    property: &str,
    limit: i64,
) -> Result<(), Failure> {
    let cause = match found(world, name, property)?.value_type {
        ValueType::Integer { max: None, .. } => Some("has no maximum".to_string()),
        ValueType::Integer { max: Some(max), .. } if max > limit => {
            Some(format!("has a maximum above {limit}"))
        }
        _ => None,
    };
    match cause {
        Some(cause) => Err(format!("property {property} of type {name} {cause}").into()),
        None => Ok(()),
    }
}

/// An agent's own setting is a required whole number that stays within `min` and `max`, so every
/// value it can hold is a valid setting. A missing bound on the property counts as outside.
pub(crate) fn own_setting(
    world: &World,
    name: &str,
    property: &str,
    min: Option<i64>,
    max: Option<i64>,
) -> Result<(), Failure> {
    let found = found(world, name, property)?;
    let cause = match found.value_type {
        _ if found.optional => Some("is optional".to_string()),
        ValueType::Integer { min: have, .. }
            if min.is_some_and(|min| have.is_none_or(|have| have < min)) =>
        {
            Some("has no minimum or one below the setting's".to_string())
        }
        ValueType::Integer { max: have, .. }
            if max.is_some_and(|max| have.is_none_or(|have| have > max)) =>
        {
            Some("has no maximum or one above the setting's".to_string())
        }
        ValueType::Integer { .. } => None,
        _ => Some("is not a whole number".to_string()),
    };
    match cause {
        Some(cause) => Err(format!("property {property} of type {name} {cause}").into()),
        None => Ok(()),
    }
}

/// The type and its property exist.
pub(crate) fn found<'a>(
    world: &'a World,
    name: &str,
    property: &str,
) -> Result<&'a Property, Failure> {
    let Some(entity_type) = world.entity_type(name) else {
        return Err(format!("type {name} does not exist").into());
    };
    let found = entity_type.properties.iter().find(|p| p.name == property);
    found.ok_or_else(|| format!("type {name} has no property {property}").into())
}

/// The property exists and `cause` finds nothing wrong with it.
fn property_ok(
    world: &World,
    name: &str,
    property: &str,
    cause: impl Fn(&Property) -> Option<&'static str>,
) -> Result<(), Failure> {
    let cause = cause(found(world, name, property)?);
    cause.map_or(Ok(()), |cause| {
        Err(format!("property {property} of type {name} {cause}").into())
    })
}

/// A required whole number of any bounds that no one may change.
pub(crate) fn fixed_whole(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::Integer { .. } if found.mutable => Some("is mutable"),
        ValueType::Integer { .. } => None,
        _ => Some("is not a whole number"),
    })
}

/// A required whole number of any bounds, negative included.
pub(crate) fn any_whole(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::Integer { .. } => None,
        _ => Some("is not a whole number"),
    })
}

/// A required whole number of any bounds, negative included, that can be changed.
pub(crate) fn changeable_whole(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::Integer { .. } if !found.mutable => Some("is immutable"),
        ValueType::Integer { .. } => None,
        _ => Some("is not a whole number"),
    })
}

/// An optional reference that can be changed.
pub(crate) fn reference(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        ValueType::Reference if !found.optional => Some("is required"),
        ValueType::Reference if !found.mutable => Some("is immutable"),
        ValueType::Reference => None,
        _ => Some("is not a reference"),
    })
}

pub(crate) fn resource<'a>(world: &'a World, name: &str) -> Result<&'a Resource, Failure> {
    world
        .resource(name)
        .ok_or_else(|| format!("resource {name} does not exist").into())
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
    match resource(world, name)?.transferable {
        true => Ok(()),
        false => Err(format!("resource {name} is not transferable").into()),
    }
}

/// The resource exists and can be turned into another.
pub(crate) fn transformable(world: &World, name: &str) -> Result<(), Failure> {
    match resource(world, name)?.transformable {
        true => Ok(()),
        false => Err(format!("resource {name} is not transformable").into()),
    }
}

/// A required text that no one may change.
pub(crate) fn fixed_text(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::String if found.mutable => Some("is mutable"),
        ValueType::String => None,
        _ => Some("is not text"),
    })
}

/// A required whole number with no bounds, which the module writes to.
pub(crate) fn unbounded_whole(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::Integer { .. } if !found.mutable => Some("is immutable"),
        ValueType::Integer {
            min: None,
            max: None,
        } => None,
        ValueType::Integer { .. } => Some("has a bound, but a loss is possible"),
        _ => Some("is not a whole number"),
    })
}

/// A required true-or-false property that can be changed.
pub(crate) fn flag(world: &World, name: &str, property: &str) -> Result<(), Failure> {
    property_ok(world, name, property, |found| match found.value_type {
        _ if found.optional => Some("is optional"),
        ValueType::Boolean if !found.mutable => Some("is immutable"),
        ValueType::Boolean => None,
        _ => Some("is not true or false"),
    })
}
