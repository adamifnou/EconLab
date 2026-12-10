//! The simulated world: registered entity types and, later, the entities.

use std::collections::{BTreeMap, BTreeSet};

use crate::schema::{EntityType, Property, RegistrationError, Value, ValueError, ValueType};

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
            check_constraints(&property.name, &property.value_type)?;
            check_value(property, &property.default).map_err(|reason| {
                RegistrationError::InvalidDefault {
                    property: property.name.clone(),
                    reason,
                }
            })?;
        }
        self.types.insert(entity_type.name.clone(), entity_type);
        Ok(())
    }

    pub fn entity_type(&self, name: &str) -> Option<&EntityType> {
        self.types.get(name)
    }
}

fn check_constraints(property: &str, value_type: &ValueType) -> Result<(), RegistrationError> {
    let name = || property.to_string();
    match value_type {
        ValueType::Integer {
            min: Some(min),
            max: Some(max),
        } if min > max => Err(RegistrationError::MinimumAboveMaximum(name())),
        ValueType::Float { min, max } => {
            if [min, max]
                .into_iter()
                .flatten()
                .any(|bound| !bound.is_finite())
            {
                return Err(RegistrationError::NonFiniteBound(name()));
            }
            match (min, max) {
                (Some(min), Some(max)) if min > max => {
                    Err(RegistrationError::MinimumAboveMaximum(name()))
                }
                _ => Ok(()),
            }
        }
        ValueType::Enumeration { allowed } => {
            if allowed.is_empty() {
                return Err(RegistrationError::NoEnumerationValues(name()));
            }
            let mut seen = BTreeSet::new();
            if allowed.iter().all(|value| seen.insert(value)) {
                Ok(())
            } else {
                Err(RegistrationError::DuplicateEnumerationValue(name()))
            }
        }
        _ => Ok(()),
    }
}

/// Checks a value against its property's type and constraints.
fn check_value(property: &Property, value: &Value) -> Result<(), ValueError> {
    if *value == Value::Null {
        return if property.optional {
            Ok(())
        } else {
            Err(ValueError::NullNotAllowed)
        };
    }
    match (&property.value_type, value) {
        (ValueType::Boolean, Value::Boolean(_)) | (ValueType::String, Value::String(_)) => Ok(()),
        (ValueType::Integer { min, max }, Value::Integer(v)) => {
            in_range(v, min.as_ref(), max.as_ref())
        }
        (ValueType::Float { min, max }, Value::Float(v)) => {
            if !v.is_finite() {
                return Err(ValueError::NotFinite);
            }
            in_range(v, min.as_ref(), max.as_ref())
        }
        (ValueType::Enumeration { allowed }, Value::Enumeration(v)) => {
            if allowed.contains(v) {
                Ok(())
            } else {
                Err(ValueError::NotAllowed)
            }
        }
        // A reference default must be null; a null default was handled above.
        (ValueType::Reference, _) => Err(ValueError::ReferenceDefault),
        _ => Err(ValueError::WrongType),
    }
}

fn in_range<T: PartialOrd>(value: &T, min: Option<&T>, max: Option<&T>) -> Result<(), ValueError> {
    if min.is_some_and(|min| value < min) || max.is_some_and(|max| value > max) {
        Err(ValueError::OutOfRange)
    } else {
        Ok(())
    }
}
