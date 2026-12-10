//! Resource definitions: what a model can count, and how.

use std::collections::BTreeMap;

use crate::error::{RegistrationError, ResourceError};
use crate::schema::EntityId;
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

/// Total inflows and outflows of a resource since the world began.
#[derive(Debug, Clone, PartialEq)]
pub struct StockFlow {
    pub inflows: i64,
    pub outflows: i64,
}

/// A registered resource and everything held of it.
#[derive(Debug)]
pub(crate) struct ResourceEntry {
    definition: Resource,
    /// Non-zero stocks only.
    stocks: BTreeMap<EntityId, i64>,
    flow: StockFlow,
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
        self.resources.push(ResourceEntry {
            definition: resource,
            stocks: BTreeMap::new(),
            flow: StockFlow {
                inflows: 0,
                outflows: 0,
            },
        });
        Ok(())
    }

    pub fn resource(&self, name: &str) -> Option<&Resource> {
        Some(&self.resources[*self.resource_index.get(name)?].definition)
    }

    /// Zero for an entity that holds none; ended entities can be read too.
    pub fn stock(&self, entity: EntityId, resource: &str) -> Result<i64, ResourceError> {
        let entry = &self.resources[self.resource_at(resource)?];
        self.status(entity)
            .map_err(|_| ResourceError::UnknownEntity(entity))?;
        Ok(entry.stocks.get(&entity).copied().unwrap_or(0))
    }

    pub fn stock_flow(&self, resource: &str) -> Result<StockFlow, ResourceError> {
        Ok(self.resources[self.resource_at(resource)?].flow.clone())
    }

    fn resource_at(&self, name: &str) -> Result<usize, ResourceError> {
        self.resource_index
            .get(name)
            .copied()
            .ok_or_else(|| ResourceError::UnknownResource(name.to_string()))
    }

    /// The shared checks of every operation, in order; returns the resource's index.
    fn check_operand(
        &self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<usize, ResourceError> {
        let index = self.resource_at(resource)?;
        let status = self
            .status(entity)
            .map_err(|_| ResourceError::UnknownEntity(entity))?;
        if status.is_closed() {
            return Err(ResourceError::EntityClosed(entity));
        }
        if amount <= 0 {
            return Err(ResourceError::AmountNotPositive(amount));
        }
        Ok(index)
    }

    /// Checks everything before changing anything.
    pub(crate) fn add_stock(
        &mut self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let index = self.check_operand(entity, resource, amount)?;
        let entry = &mut self.resources[index];
        let overflow = || ResourceError::Overflow(resource.to_string());
        let inflows = entry
            .flow
            .inflows
            .checked_add(amount)
            .ok_or_else(overflow)?;
        let held = entry.stocks.get(&entity).copied().unwrap_or(0);
        let new = held.checked_add(amount).ok_or_else(overflow)?;
        entry.flow.inflows = inflows;
        entry.set(entity, new);
        Ok(())
    }

    pub(crate) fn remove_stock(
        &mut self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let index = self.check_operand(entity, resource, amount)?;
        let entry = &mut self.resources[index];
        let new = entry.after_taking(entity, resource, amount)?;
        let outflows = entry
            .flow
            .outflows
            .checked_add(amount)
            .ok_or_else(|| ResourceError::Overflow(resource.to_string()))?;
        entry.flow.outflows = outflows;
        entry.set(entity, new);
        Ok(())
    }

    pub(crate) fn transfer_stock(
        &mut self,
        from: EntityId,
        to: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let index = self.check_operand(from, resource, amount)?;
        self.check_operand(to, resource, amount)?;
        if from == to {
            return Err(ResourceError::SameEntity(from));
        }
        let entry = &mut self.resources[index];
        if !entry.definition.transferable {
            return Err(ResourceError::NotTransferable(resource.to_string()));
        }
        let left = entry.after_taking(from, resource, amount)?;
        let received = entry
            .held(to)
            .checked_add(amount)
            .ok_or_else(|| ResourceError::Overflow(resource.to_string()))?;
        entry.set(from, left);
        entry.set(to, received);
        Ok(())
    }

    /// Reverses a recorded `transfer`.
    pub(crate) fn undo_transfer(
        &mut self,
        from: EntityId,
        to: EntityId,
        resource: &str,
        amount: i64,
    ) {
        if let Some(&index) = self.resource_index.get(resource) {
            let entry = &mut self.resources[index];
            let (from_held, to_held) = (entry.held(from), entry.held(to));
            entry.set(from, from_held + amount);
            entry.set(to, to_held - amount);
        }
    }

    /// Reverses a recorded `add` or `remove`; the old state was valid, so no checks.
    pub(crate) fn undo_stock(
        &mut self,
        entity: EntityId,
        resource: &str,
        amount: i64,
        added: bool,
    ) {
        if let Some(&index) = self.resource_index.get(resource) {
            let entry = &mut self.resources[index];
            let held = entry.stocks.get(&entity).copied().unwrap_or(0);
            if added {
                entry.flow.inflows -= amount;
                entry.set(entity, held - amount);
            } else {
                entry.flow.outflows -= amount;
                entry.set(entity, held + amount);
            }
        }
    }
}

impl ResourceEntry {
    fn held(&self, entity: EntityId) -> i64 {
        self.stocks.get(&entity).copied().unwrap_or(0)
    }

    /// What `entity` would hold after giving up `amount`, or `NotEnough`.
    fn after_taking(
        &self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<i64, ResourceError> {
        let held = self.held(entity);
        held.checked_sub(amount)
            .filter(|left| *left >= 0)
            .ok_or_else(|| ResourceError::NotEnough {
                entity,
                resource: resource.to_string(),
                held,
                needed: amount,
            })
    }

    fn set(&mut self, entity: EntityId, amount: i64) {
        if amount == 0 {
            self.stocks.remove(&entity);
        } else {
            self.stocks.insert(entity, amount);
        }
    }
}
