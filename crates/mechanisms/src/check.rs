//! What modules check at install, since the compiler cannot.

use econlab_kernel::World;

use crate::Failure;

/// The type exists and has each of the properties.
pub(crate) fn entity_type(world: &World, name: &str, properties: &[&str]) -> Result<(), Failure> {
    let Some(found) = world.entity_type(name) else {
        return Err(format!("type {name} does not exist").into());
    };
    for property in properties {
        if !found.properties.iter().any(|p| p.name == *property) {
            return Err(format!("type {name} has no property {property}").into());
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
