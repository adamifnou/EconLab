//! Transactions: the changes made to a world, recorded as one permanent event.

use std::mem;
use std::ops::Deref;

use crate::error::EntityError;
use crate::schema::{EntityId, Status, Value};
use crate::world::World;

/// Opaque identifier issued by a `World`, in commit order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventId(pub(crate) u64);

#[derive(Debug, Clone, PartialEq)]
pub struct TransactionInfo {
    pub kind: String,
    pub tick: u64,
    pub source: Option<EntityId>,
    pub related: Vec<EntityId>,
    pub causes: Vec<EventId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub info: TransactionInfo,
    pub changes: Vec<Change>,
}

/// Each change keeps the values before it, so the list can drive an undo.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Created {
        entity: EntityId,
    },
    Property {
        entity: EntityId,
        name: String,
        before: Value,
        after: Value,
    },
    Status {
        entity: EntityId,
        before: Status,
        after: Status,
    },
}

/// Why a transaction was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionError {}

pub struct Transaction<'a> {
    world: &'a mut World,
    info: TransactionInfo,
    changes: Vec<Change>,
}

impl World {
    pub fn begin(&mut self, info: TransactionInfo) -> Result<Transaction<'_>, TransactionError> {
        Ok(Transaction {
            world: self,
            info,
            changes: Vec::new(),
        })
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }
}

impl Deref for Transaction<'_> {
    type Target = World;

    fn deref(&self) -> &World {
        self.world
    }
}

impl Drop for Transaction<'_> {
    /// Undoes whatever is still uncommitted, newest change first.
    fn drop(&mut self) {
        for change in self.changes.iter().rev() {
            self.world.undo(change);
        }
    }
}

impl Transaction<'_> {
    pub fn create_entity(
        &mut self,
        type_name: &str,
        values: &[(&str, Value)],
    ) -> Result<EntityId, EntityError> {
        let entity = self
            .world
            .create_entity(type_name, self.info.tick, values)?;
        self.changes.push(Change::Created { entity });
        Ok(entity)
    }

    pub fn set_property(
        &mut self,
        id: EntityId,
        name: &str,
        value: Value,
    ) -> Result<(), EntityError> {
        let before = self.world.property(id, name);
        self.world.set_property(id, name, value.clone())?;
        self.changes.push(Change::Property {
            entity: id,
            name: name.to_string(),
            before: before?,
            after: value,
        });
        Ok(())
    }

    pub fn set_status(&mut self, id: EntityId, status: Status) -> Result<(), EntityError> {
        let before = self.world.status(id);
        self.world.set_status(id, status)?;
        self.changes.push(Change::Status {
            entity: id,
            before: before?,
            after: status,
        });
        Ok(())
    }

    pub fn commit(mut self) -> Result<EventId, TransactionError> {
        let id = EventId(self.world.events.len() as u64);
        self.world.events.push(Event {
            id,
            info: self.info.clone(),
            changes: mem::take(&mut self.changes),
        });
        Ok(id)
    }
}
