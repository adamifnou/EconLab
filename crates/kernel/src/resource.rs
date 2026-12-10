//! Resource definitions: what a model can count, and how.

use crate::error::{RegistrationError, ResourceError, StockMismatch};
use crate::schema::EntityId;
use crate::transaction::Change;
use crate::world::World;
use serde::{Deserialize, Serialize};

/// A recorded label; the kernel does not act on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ResourceNature {
    Consumable,
    Durable,
    Renewable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
    pub(crate) definition: Resource,
    // Invariant: every stock is >= 0 and the stocks sum to inflows - outflows <= i64::MAX,
    // so arithmetic that keeps to that cannot overflow.
    /// By entity id; an entity past the end holds zero. Grows only when a stock is set.
    stocks: Vec<i64>,
    /// How many stocks are non-zero, so emptiness needs no search.
    holders: usize,
    pub(crate) flow: StockFlow,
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
            stocks: Vec::new(),
            holders: 0,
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
        Ok(entry.held(entity))
    }

    pub fn stock_flow(&self, resource: &str) -> Result<StockFlow, ResourceError> {
        Ok(self.resources[self.resource_at(resource)?].flow.clone())
    }

    /// The first resource, in registration order, that `entity` holds.
    pub(crate) fn first_held(&self, entity: EntityId) -> Option<&str> {
        let held = self.resources.iter().find(|e| e.held(entity) != 0);
        held.map(|e| e.definition.name.as_str())
    }

    /// The first non-storable resource, in registration order, that anyone still holds.
    pub(crate) fn first_unexpired(&self) -> Option<&str> {
        let left = self
            .resources
            .iter()
            .find(|e| !e.definition.storable && e.holders != 0);
        left.map(|e| e.definition.name.as_str())
    }

    /// Removes all stock of non-storable resources: resources in registration order,
    /// then entities in identifier order. Returns one change per stock removed.
    pub(crate) fn expire_stock(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        for entry in self.resources.iter_mut().filter(|e| !e.definition.storable) {
            let stocks: Vec<_> = entry.nonzero().collect();
            for (entity, amount) in stocks {
                entry.take(entity, amount);
                changes.push(Change::Expired {
                    entity,
                    resource: entry.definition.name.clone(),
                    amount,
                });
            }
        }
        changes
    }

    /// Confirms, for every resource, that the stocks sum to inflows minus outflows.
    /// Reports the first mismatch in registration order.
    pub fn check_stocks(&self) -> Result<(), StockMismatch> {
        for entry in &self.resources {
            let actual: i128 = entry.stocks.iter().map(|&n| i128::from(n)).sum();
            let expected = i128::from(entry.flow.inflows) - i128::from(entry.flow.outflows);
            if actual != expected {
                return Err(StockMismatch {
                    resource: entry.definition.name.clone(),
                    // The difference of two i64 may not fit one when a total is corrupted.
                    expected: expected.clamp(i64::MIN.into(), i64::MAX.into()) as i64,
                    actual,
                });
            }
        }
        Ok(())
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
        entry.check_give(resource, amount)?;
        entry.give(entity, amount);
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
        entry.check_take(entity, resource, amount)?;
        entry.take(entity, amount);
        Ok(())
    }

    /// Validates every input and output before applying any, so applying cannot fail.
    pub(crate) fn transform_stock(
        &mut self,
        entity: EntityId,
        inputs: &[(&str, i64)],
        outputs: &[(&str, i64)],
    ) -> Result<(), ResourceError> {
        if inputs.is_empty() {
            return Err(ResourceError::NoInputs);
        }
        if outputs.is_empty() {
            return Err(ResourceError::NoOutputs);
        }
        let mut taking = Vec::new();
        for &(resource, amount) in inputs {
            let index = self.check_operand(entity, resource, amount)?;
            if taking.iter().any(|&(seen, _)| seen == index) {
                return Err(ResourceError::DuplicateResource(resource.to_string()));
            }
            let entry = &self.resources[index];
            if !entry.definition.transformable {
                return Err(ResourceError::NotTransformable(resource.to_string()));
            }
            entry.check_take(entity, resource, amount)?;
            taking.push((index, amount));
        }
        let mut giving = Vec::new();
        for &(resource, amount) in outputs {
            let index = self.check_operand(entity, resource, amount)?;
            if giving.iter().any(|&(seen, _)| seen == index) {
                return Err(ResourceError::DuplicateResource(resource.to_string()));
            }
            self.resources[index].check_give(resource, amount)?;
            giving.push((index, amount));
        }
        for (index, amount) in taking {
            self.resources[index].take(entity, amount);
        }
        for (index, amount) in giving {
            self.resources[index].give(entity, amount);
        }
        Ok(())
    }

    /// Reverses a recorded `transform`: outputs first, the reverse of how it was applied.
    pub(crate) fn undo_transform(
        &mut self,
        entity: EntityId,
        inputs: &[(String, i64)],
        outputs: &[(String, i64)],
    ) {
        for (resource, amount) in outputs {
            if let Some(&index) = self.resource_index.get(resource) {
                self.resources[index].ungive(entity, *amount);
            }
        }
        for (resource, amount) in inputs {
            if let Some(&index) = self.resource_index.get(resource) {
                self.resources[index].untake(entity, *amount);
            }
        }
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
        let left = entry.check_take(from, resource, amount)?;
        let received = entry.held(to) + amount;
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
            if added {
                entry.ungive(entity, amount);
            } else {
                entry.untake(entity, amount);
            }
        }
    }
}

impl ResourceEntry {
    pub(crate) fn set(&mut self, entity: EntityId, amount: i64) {
        let old = self.held(entity);
        if old == 0 && amount == 0 {
            return;
        }
        let index = entity.0 as usize;
        if index >= self.stocks.len() {
            self.stocks.resize(index + 1, 0);
        }
        self.stocks[index] = amount;
        self.holders = self.holders + usize::from(old == 0) - usize::from(amount == 0);
    }

    /// Non-zero stocks, in entity-id order.
    pub(crate) fn nonzero(&self) -> impl Iterator<Item = (EntityId, i64)> + '_ {
        let held = self.stocks.iter().enumerate();
        held.filter(|&(_, &n)| n != 0)
            .map(|(i, &n)| (EntityId(i as u64), n))
    }

    /// The same resource with nothing held and no flows.
    pub(crate) fn emptied(&self) -> Self {
        Self {
            definition: self.definition.clone(),
            stocks: Vec::new(),
            holders: 0,
            flow: StockFlow {
                inflows: 0,
                outflows: 0,
            },
        }
    }

    fn held(&self, entity: EntityId) -> i64 {
        self.stocks.get(entity.0 as usize).copied().unwrap_or(0)
    }

    /// What `entity` would hold after giving up `amount`, or `NotEnough`.
    fn check_take(
        &self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<i64, ResourceError> {
        let held = self.held(entity);
        // Not below zero, so the outflows (at most the inflows) cannot overflow either.
        held.checked_sub(amount)
            .filter(|left| *left >= 0)
            .ok_or_else(|| ResourceError::NotEnough {
                entity,
                resource: resource.to_string(),
                held,
                needed: amount,
            })
    }

    /// Whether the inflows can count `amount`. Stock never exceeds inflows, so it fits too.
    fn check_give(&self, resource: &str, amount: i64) -> Result<(), ResourceError> {
        self.flow
            .inflows
            .checked_add(amount)
            .map(drop)
            .ok_or_else(|| ResourceError::Overflow(resource.to_string()))
    }

    // The four below only run after the checks above: stocks stay within 0..=inflows.
    fn take(&mut self, entity: EntityId, amount: i64) {
        self.flow.outflows += amount;
        self.set(entity, self.held(entity) - amount);
    }

    fn give(&mut self, entity: EntityId, amount: i64) {
        self.flow.inflows += amount;
        self.set(entity, self.held(entity) + amount);
    }

    fn untake(&mut self, entity: EntityId, amount: i64) {
        self.flow.outflows -= amount;
        self.set(entity, self.held(entity) + amount);
    }

    fn ungive(&mut self, entity: EntityId, amount: i64) {
        self.flow.inflows -= amount;
        self.set(entity, self.held(entity) - amount);
    }
}

#[cfg(test)]
mod tests;
