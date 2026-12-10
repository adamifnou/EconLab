//! Transactions: the changes made to a world, recorded as one permanent event.

use std::mem;
use std::ops::Deref;

use crate::error::{EntityError, ResourceError, TransactionError};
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
    Added {
        entity: EntityId,
        resource: String,
        amount: i64,
    },
    Removed {
        entity: EntityId,
        resource: String,
        amount: i64,
    },
    Expired {
        entity: EntityId,
        resource: String,
        amount: i64,
    },
    Transformed {
        entity: EntityId,
        inputs: Vec<(String, i64)>,
        outputs: Vec<(String, i64)>,
    },
    Transferred {
        from: EntityId,
        to: EntityId,
        resource: String,
        amount: i64,
    },
}

/// An open set of changes to a world. Dropping it without `commit` rolls everything back.
///
/// Never leak it (`mem::forget`): that skips the rollback and keeps changes no event records.
pub struct Transaction<'a> {
    world: &'a mut World,
    info: TransactionInfo,
    changes: Vec<Change>,
    /// The first refused operation: it blocks the commit.
    refused: Option<TransactionError>,
}

impl World {
    pub fn begin(&mut self, info: TransactionInfo) -> Result<Transaction<'_>, TransactionError> {
        if info.kind.is_empty() {
            return Err(TransactionError::EmptyKind);
        }
        if info.tick < self.last_tick {
            return Err(TransactionError::TickInPast {
                last: self.last_tick,
                given: info.tick,
            });
        }
        if let Some(&id) = info
            .source
            .iter()
            .chain(&info.related)
            .find(|&&id| self.status(id).is_err())
        {
            return Err(TransactionError::UnknownEntity(id));
        }
        if let Some(&id) = info.causes.iter().find(|id| id.0 >= self.next_event) {
            return Err(TransactionError::UnknownCause(id));
        }
        if info.tick > self.last_tick
            && let Some(resource) = self.first_unexpired()
        {
            return Err(TransactionError::Unexpired(resource.to_string()));
        }
        Ok(Transaction {
            world: self,
            info,
            changes: Vec::new(),
            refused: None,
        })
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Hands the recorded events to the caller; identifiers and ticks carry on.
    pub fn take_events(&mut self) -> Vec<Event> {
        mem::take(&mut self.events)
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
        let result = self.world.create_entity(type_name, self.info.tick, values);
        if let Ok(entity) = result {
            self.changes.push(Change::Created { entity });
        }
        self.note(result)
    }

    pub fn set_property(
        &mut self,
        id: EntityId,
        name: &str,
        value: Value,
    ) -> Result<(), EntityError> {
        let before = self.world.property(id, name);
        let result = self.world.set_property(id, name, value.clone());
        if let (Ok(()), Ok(before)) = (&result, before) {
            self.changes.push(Change::Property {
                entity: id,
                name: name.to_string(),
                before,
                after: value,
            });
        }
        self.note(result)
    }

    pub fn set_status(&mut self, id: EntityId, status: Status) -> Result<(), EntityError> {
        let before = self.world.status(id);
        let result = self.world.set_status(id, status);
        if let (Ok(()), Ok(before)) = (&result, before) {
            self.changes.push(Change::Status {
                entity: id,
                before,
                after: status,
            });
        }
        self.note(result)
    }

    pub fn add(
        &mut self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let result = self.world.add_stock(entity, resource, amount);
        if result.is_ok() {
            self.changes.push(Change::Added {
                entity,
                resource: resource.to_string(),
                amount,
            });
        }
        self.note(result)
    }

    pub fn remove(
        &mut self,
        entity: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let result = self.world.remove_stock(entity, resource, amount);
        if result.is_ok() {
            self.changes.push(Change::Removed {
                entity,
                resource: resource.to_string(),
                amount,
            });
        }
        self.note(result)
    }

    pub fn transfer(
        &mut self,
        from: EntityId,
        to: EntityId,
        resource: &str,
        amount: i64,
    ) -> Result<(), ResourceError> {
        let result = self.world.transfer_stock(from, to, resource, amount);
        if result.is_ok() {
            self.changes.push(Change::Transferred {
                from,
                to,
                resource: resource.to_string(),
                amount,
            });
        }
        self.note(result)
    }

    pub fn transform(
        &mut self,
        entity: EntityId,
        inputs: &[(&str, i64)],
        outputs: &[(&str, i64)],
    ) -> Result<(), ResourceError> {
        let result = self.world.transform_stock(entity, inputs, outputs);
        if result.is_ok() {
            let owned =
                |list: &[(&str, i64)]| list.iter().map(|&(r, n)| (r.to_string(), n)).collect();
            self.changes.push(Change::Transformed {
                entity,
                inputs: owned(inputs),
                outputs: owned(outputs),
            });
        }
        self.note(result)
    }

    /// Removes all stock of every non-storable resource, one change per stock.
    pub fn expire(&mut self) {
        let expired = self.world.expire_stock();
        self.changes.extend(expired);
    }

    /// Passes a result through, keeping the first refusal.
    fn note<T, E: Clone + Into<TransactionError>>(&mut self, result: Result<T, E>) -> Result<T, E> {
        if let Err(error) = &result {
            self.refused.get_or_insert_with(|| error.clone().into());
        }
        result
    }

    pub fn commit(mut self) -> Result<EventId, TransactionError> {
        if let Some(error) = self.refused.take() {
            return Err(error);
        }
        if self.changes.is_empty() {
            return Err(TransactionError::NothingToCommit);
        }
        for invariant in &self.world.invariants {
            (invariant.check)(self.world, &self.changes).map_err(|reason| {
                TransactionError::Invariant {
                    name: invariant.name.clone(),
                    reason: reason.to_string(),
                }
            })?;
        }
        self.world.last_tick = self.info.tick;
        let id = EventId(self.world.next_event);
        self.world.next_event += 1;
        self.world.events.push(Event {
            id,
            info: self.info.clone(),
            changes: mem::take(&mut self.changes),
        });
        Ok(id)
    }
}
