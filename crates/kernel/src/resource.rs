//! Resource definitions: what a model can count, and how.

use crate::error::RegistrationError;
use crate::world::World;

/// A recorded label; the kernel does not act on it.
#[derive(Debug, Clone, PartialEq)]
pub enum ResourceNature {
    Consumable,
    Durable,
    Renewable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resource {
    pub name: String,
    /// The smallest unit counted, such as grams.
    pub unit: String,
    pub nature: ResourceNature,
    pub storable: bool,
    pub transformable: bool,
    pub transferable: bool,
    pub location_dependent: bool,
}

impl World {
    pub fn register_resource(&mut self, resource: Resource) -> Result<(), RegistrationError> {
        if resource.name.is_empty() {
            return Err(RegistrationError::EmptyResourceName);
        }
        if self.resource_index.contains_key(&resource.name) {
            return Err(RegistrationError::DuplicateResourceName(resource.name));
        }
        if resource.unit.is_empty() {
            return Err(RegistrationError::EmptyUnit(resource.name));
        }
        self.resource_index
            .insert(resource.name.clone(), self.resources.len());
        self.resources.push(resource);
        Ok(())
    }

    pub fn resource(&self, name: &str) -> Option<&Resource> {
        self.resources.get(*self.resource_index.get(name)?)
    }
}
