//! The simulated world: registered entity types, and the entities created from them.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use crate::error::{EntityError, RegistrationError, ValueError};
use crate::random::Random;
use crate::resource::ResourceEntry;
use crate::schema::{DefaultValue, EntityId, EntityType, Property, Status, Value, ValueType};
use crate::store::Table;
use crate::transaction::{Change, Event};

#[derive(Debug)]
pub(crate) struct TypeEntry {
    pub(crate) definition: EntityType,
    pub(crate) table: Table,
    /// Entities neither ended nor archived, so `living` need not scan every entity.
    pub(crate) living: BTreeSet<EntityId>,
}

#[derive(Debug)]
pub(crate) struct Record {
    pub(crate) type_index: usize,
    pub(crate) row: usize,
    pub(crate) created_at: u64,
    pub(crate) status: Status,
}

type InvariantFn = dyn Fn(&World, &[Change]) -> Result<(), Box<dyn std::error::Error>>;

/// A named check that a transaction's changes must pass to commit.
pub struct Invariant {
    pub name: String,
    /// Says why the changes are refused. Receives the world with the changes already made.
    pub check: Box<InvariantFn>,
}

// A closure has no Debug, so show the name only.
impl std::fmt::Debug for Invariant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invariant")
            .field("name", &self.name)
            .finish()
    }
}

#[derive(Debug, Default)]
pub struct World {
    pub(crate) types: Vec<TypeEntry>,
    pub(crate) type_index: BTreeMap<String, usize>,
    /// In registration order.
    pub(crate) resources: Vec<ResourceEntry>,
    pub(crate) resource_index: BTreeMap<String, usize>,
    /// Indexed by entity id: ids are issued in creation order and never reused.
    pub(crate) entities: Vec<Record>,
    /// Committed events not yet taken, in commit order.
    pub(crate) events: Vec<Event>,
    /// Next event id: ids are never reused, even after `take_events`.
    pub(crate) next_event: u64,
    /// Tick of the last committed transaction; kept apart so taking events leaves it.
    pub(crate) last_tick: u64,
    /// In registration order.
    pub(crate) invariants: Vec<Invariant>,
    /// Seeds the draws of ranged defaults.
    pub(crate) seed: u64,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    /// The seed of the draws for ranged defaults; `Model::start` gives it the manifest's seed.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    pub fn register_type(&mut self, entity_type: EntityType) -> Result<(), RegistrationError> {
        if entity_type.name.is_empty() {
            return Err(RegistrationError::EmptyTypeName);
        }
        if self.type_index.contains_key(&entity_type.name) {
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
            match &property.default {
                DefaultValue::Fixed(default) => {
                    property.check_value(default).map_err(|reason| {
                        RegistrationError::InvalidDefault {
                            property: property.name.clone(),
                            reason,
                        }
                    })?;
                }
                DefaultValue::Between { low, high } => {
                    let holds = match property.value_type {
                        ValueType::Integer { min, max } => {
                            low <= high
                                && min.is_none_or(|m| *low >= m)
                                && max.is_none_or(|m| *high <= m)
                        }
                        _ => false,
                    };
                    if !holds {
                        return Err(RegistrationError::InvalidRange {
                            entity_type: entity_type.name.clone(),
                            property: property.name.clone(),
                        });
                    }
                }
            }
        }
        let table = Table::new(entity_type.properties.iter().map(|p| &p.value_type));
        self.type_index
            .insert(entity_type.name.clone(), self.types.len());
        self.types.push(TypeEntry {
            definition: entity_type,
            table,
            living: BTreeSet::new(),
        });
        Ok(())
    }

    pub fn add_invariant(&mut self, invariant: Invariant) -> Result<(), RegistrationError> {
        if invariant.name.is_empty() {
            return Err(RegistrationError::EmptyInvariantName);
        }
        if self.invariants.iter().any(|i| i.name == invariant.name) {
            return Err(RegistrationError::DuplicateInvariant(invariant.name));
        }
        self.invariants.push(invariant);
        Ok(())
    }

    pub fn entity_type(&self, name: &str) -> Option<&EntityType> {
        let index = *self.type_index.get(name)?;
        Some(&self.types[index].definition)
    }

    /// In registration order.
    pub fn entity_types(&self) -> impl Iterator<Item = &EntityType> {
        self.types.iter().map(|entry| &entry.definition)
    }

    pub(crate) fn create_entity(
        &mut self,
        type_name: &str,
        tick: u64,
        values: &[(&str, Value)],
    ) -> Result<EntityId, EntityError> {
        let type_index = *self
            .type_index
            .get(type_name)
            .ok_or_else(|| EntityError::UnknownType(type_name.to_string()))?;
        let given = self.validate_given(type_index, values)?;
        let id = EntityId(self.entities.len() as u64);
        let entry = &mut self.types[type_index];
        let seed = self.seed;
        let drawn = entry
            .definition
            .properties
            .iter()
            .zip(&given)
            .enumerate()
            .map(
                |(position, (property, given))| match (&property.default, given) {
                    (_, Some(index)) => Cow::Borrowed(&values[*index].1),
                    (DefaultValue::Fixed(value), None) => Cow::Borrowed(value),
                    (DefaultValue::Between { low, high }, None) => Cow::Owned(Value::Integer(
                        Random::new(seed, "defaults")
                            .for_entity(id)
                            .split(position as u64)
                            .between(*low, *high)
                            .expect("registration refused a range with low above high"),
                    )),
                },
            );
        let row = entry.table.push_row(drawn);
        self.entities.push(Record {
            type_index,
            row,
            created_at: tick,
            status: Status::Created,
        });
        self.types[type_index].living.insert(id);
        Ok(id)
    }

    /// Checks every given value; returns, per property, the index in `values` that sets it.
    fn validate_given(
        &self,
        type_index: usize,
        values: &[(&str, Value)],
    ) -> Result<Vec<Option<usize>>, EntityError> {
        let properties = &self.types[type_index].definition.properties;
        let mut given = vec![None; properties.len()];
        for (index, (name, value)) in values.iter().enumerate() {
            let slot = properties
                .iter()
                .position(|p| p.name == *name)
                .ok_or_else(|| EntityError::UnknownProperty(name.to_string()))?;
            self.validate_value(&properties[slot], value)?;
            if given[slot].is_some() {
                return Err(EntityError::DuplicateProperty(name.to_string()));
            }
            given[slot] = Some(index);
        }
        Ok(given)
    }

    fn validate_value(&self, property: &Property, value: &Value) -> Result<(), EntityError> {
        check_value_with(property, value, |id| self.check_reference(id)).map_err(|reason| {
            EntityError::InvalidValue {
                property: property.name.clone(),
                reason,
            }
        })
    }

    fn check_reference(&self, id: EntityId) -> Result<(), ValueError> {
        match self.record(id).map(|record| record.status) {
            Err(_) => Err(ValueError::ReferenceNotFound),
            Ok(status) if status.is_closed() => Err(ValueError::ReferenceClosed),
            Ok(_) => Ok(()),
        }
    }

    /// The entities of one type that are neither ended nor archived, in identifier order.
    pub fn living(&self, type_name: &str) -> impl Iterator<Item = EntityId> {
        self.type_index
            .get(type_name)
            .into_iter()
            .flat_map(|&index| self.types[index].living.iter().copied())
    }

    /// In identifier order.
    pub fn entity_ids(&self) -> impl Iterator<Item = EntityId> {
        (0..self.entities.len() as u64).map(EntityId)
    }

    pub fn type_name(&self, id: EntityId) -> Result<&str, EntityError> {
        let record = self.record(id)?;
        Ok(&self.types[record.type_index].definition.name)
    }

    pub fn created_at(&self, id: EntityId) -> Result<u64, EntityError> {
        Ok(self.record(id)?.created_at)
    }

    pub fn status(&self, id: EntityId) -> Result<Status, EntityError> {
        Ok(self.record(id)?.status)
    }

    pub fn property(&self, id: EntityId, name: &str) -> Result<Value, EntityError> {
        let record = self.record(id)?;
        let column = self.column_of(record, name)?;
        Ok(self.types[record.type_index].table.get(column, record.row))
    }

    pub(crate) fn set_property(
        &mut self,
        id: EntityId,
        name: &str,
        value: Value,
    ) -> Result<(), EntityError> {
        let record = self.record(id)?;
        if record.status.is_closed() {
            return Err(EntityError::EntityClosed(id));
        }
        let column = self.column_of(record, name)?;
        let (type_index, row) = (record.type_index, record.row);
        let property = &self.types[type_index].definition.properties[column];
        if !property.mutable {
            return Err(EntityError::ImmutableProperty(name.to_string()));
        }
        self.validate_value(property, &value)?;
        self.types[type_index].table.set(column, row, &value);
        Ok(())
    }

    pub(crate) fn set_status(&mut self, id: EntityId, status: Status) -> Result<(), EntityError> {
        let index = self.record_index(id)?;
        let from = self.entities[index].status;
        if !from.can_become(status) {
            return Err(EntityError::InvalidTransition { from, to: status });
        }
        if status == Status::Ended
            && let Some(resource) = self.first_held(id)
        {
            return Err(EntityError::HoldsStock {
                entity: id,
                resource: resource.to_string(),
            });
        }
        if status == Status::Ended {
            let type_index = self.entities[index].type_index;
            self.types[type_index].living.remove(&id);
        }
        self.entities[index].status = status;
        Ok(())
    }

    /// Reverses a change made by a transaction. Changes must be undone newest first.
    /// Skips validation: the old state was valid, and entities may have closed since.
    pub(crate) fn undo(&mut self, change: &Change) {
        match change {
            Change::Created { entity } => {
                if let Some(record) = self.entities.pop() {
                    debug_assert_eq!(entity.0 as usize, self.entities.len());
                    self.types[record.type_index].table.pop_row();
                    self.types[record.type_index].living.remove(entity);
                }
            }
            Change::Property {
                entity,
                name,
                before,
                ..
            } => {
                if let Ok(record) = self.record(*entity)
                    && let Ok(column) = self.column_of(record, name)
                {
                    let (type_index, row) = (record.type_index, record.row);
                    self.types[type_index].table.set(column, row, before);
                }
            }
            Change::Added {
                entity,
                resource,
                amount,
            } => self.undo_stock(*entity, resource, *amount, true),
            Change::Removed {
                entity,
                resource,
                amount,
            }
            | Change::Expired {
                entity,
                resource,
                amount,
            } => self.undo_stock(*entity, resource, *amount, false),
            Change::Transformed {
                entity,
                inputs,
                outputs,
            } => self.undo_transform(*entity, inputs, outputs),
            Change::Transferred {
                from,
                to,
                resource,
                amount,
            } => self.undo_transfer(*from, *to, resource, *amount),
            Change::Status { entity, before, .. } => {
                if let Ok(index) = self.record_index(*entity) {
                    self.entities[index].status = *before;
                    let type_index = self.entities[index].type_index;
                    if before.is_closed() {
                        self.types[type_index].living.remove(entity);
                    } else {
                        self.types[type_index].living.insert(*entity);
                    }
                }
            }
        }
    }

    fn column_of(&self, record: &Record, name: &str) -> Result<usize, EntityError> {
        self.types[record.type_index]
            .definition
            .properties
            .iter()
            .position(|p| p.name == name)
            .ok_or_else(|| EntityError::UnknownProperty(name.to_string()))
    }

    fn record(&self, id: EntityId) -> Result<&Record, EntityError> {
        Ok(&self.entities[self.record_index(id)?])
    }

    fn record_index(&self, id: EntityId) -> Result<usize, EntityError> {
        usize::try_from(id.0)
            .ok()
            .filter(|index| *index < self.entities.len())
            .ok_or(EntityError::UnknownEntity(id))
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

impl Property {
    /// Checks a value against this property's type and constraints, as a default is checked:
    /// any non-null reference is refused, since a default cannot name an entity.
    pub fn check_value(&self, value: &Value) -> Result<(), ValueError> {
        check_value_with(self, value, |_| Err(ValueError::ReferenceDefault))
    }
}

/// Checks a value against its property's type and constraints.
///
/// `reference` judges an entity reference, which depends on where the value is used.
pub(crate) fn check_value_with(
    property: &Property,
    value: &Value,
    reference: impl Fn(EntityId) -> Result<(), ValueError>,
) -> Result<(), ValueError> {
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
        (ValueType::Reference, Value::Reference(id)) => reference(*id),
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
