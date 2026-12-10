//! The simulated world: registered entity types and, later, the entities.

use std::collections::BTreeMap;

use crate::schema::{EntityType, RegistrationError};

#[derive(Debug, Default)]
pub struct World {
    types: BTreeMap<String, EntityType>,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_type(&mut self, entity_type: EntityType) -> Result<(), RegistrationError> {
        self.types.insert(entity_type.name.clone(), entity_type);
        Ok(())
    }

    pub fn entity_type(&self, name: &str) -> Option<&EntityType> {
        self.types.get(name)
    }
}
