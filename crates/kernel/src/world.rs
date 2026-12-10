//! The simulated world: registered entity types and, later, the entities.

use std::collections::{BTreeMap, BTreeSet};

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
        if entity_type.name.is_empty() {
            return Err(RegistrationError::EmptyTypeName);
        }
        if self.types.contains_key(&entity_type.name) {
            return Err(RegistrationError::DuplicateTypeName(entity_type.name));
        }
        let mut seen = BTreeSet::new();
        for property in &entity_type.properties {
            if property.name.is_empty() {
                return Err(RegistrationError::EmptyPropertyName);
            }
            if !seen.insert(property.name.as_str()) {
                return Err(RegistrationError::DuplicatePropertyName(
                    property.name.clone(),
                ));
            }
        }
        self.types.insert(entity_type.name.clone(), entity_type);
        Ok(())
    }

    pub fn entity_type(&self, name: &str) -> Option<&EntityType> {
        self.types.get(name)
    }
}
