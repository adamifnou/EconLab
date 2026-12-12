//! Copying a simulation's state out and putting it back.

use crate::error::{RestoreError, StepError, StockMismatch, ValueError};
use crate::resource::ResourceEntry;
use crate::resource::StockFlow;
use crate::schema::{EntityId, Status, Value};
use crate::simulation::Simulation;
use crate::store::Table;
use crate::world::{Record, World, check_value_with};
use serde::{Deserialize, Serialize};

/// A simulation's state between two ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    tick: u64,
    next_event: u64,
    types: Vec<SavedType>,
    entities: Vec<SavedEntity>,
    resources: Vec<SavedResource>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedType {
    name: String,
    properties: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedEntity {
    entity_type: String,
    status: Status,
    created_at: u64,
    values: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedResource {
    name: String,
    inflows: i64,
    outflows: i64,
    stocks: Vec<(EntityId, i64)>,
}

impl Simulation {
    /// Refused, with the error that stopped it, if the simulation has stopped.
    pub fn snapshot(&self) -> Result<Snapshot, StepError> {
        if let Some(error) = &self.stopped {
            return Err(error.clone());
        }
        let world = &self.world;
        let types = world.types.iter().map(|entry| SavedType {
            name: entry.definition.name.clone(),
            properties: entry
                .definition
                .properties
                .iter()
                .map(|p| p.name.clone())
                .collect(),
        });
        let entities = world.entities.iter().map(|record| {
            let entry = &world.types[record.type_index];
            SavedEntity {
                entity_type: entry.definition.name.clone(),
                status: record.status,
                created_at: record.created_at,
                values: (0..entry.definition.properties.len())
                    .map(|column| entry.table.get(column, record.row))
                    .collect(),
            }
        });
        let resources = world.resources.iter().map(|entry| SavedResource {
            name: entry.definition.name.clone(),
            inflows: entry.flow.inflows,
            outflows: entry.flow.outflows,
            stocks: entry.nonzero().collect(),
        });
        Ok(Snapshot {
            tick: self.tick,
            next_event: world.next_event,
            types: types.collect(),
            entities: entities.collect(),
            resources: resources.collect(),
        })
    }

    /// Replaces the state, or changes nothing and says why not.
    pub fn restore(&mut self, snapshot: &Snapshot) -> Result<(), RestoreError> {
        for (what, number) in [
            ("tick", snapshot.tick),
            ("next event number", snapshot.next_event),
        ] {
            if i64::try_from(number).is_err() {
                return Err(RestoreError::NumberTooBig { what, number });
            }
        }
        let world = &self.world;
        check_types(world, snapshot)?;
        let (tables, records) = build_entities(world, snapshot)?;
        let resources = build_resources(world, snapshot, &records)?;

        let world = &mut self.world;
        for (entry, table) in world.types.iter_mut().zip(tables) {
            entry.table = table;
        }
        world.entities = records;
        for entry in &mut world.types {
            entry.living.clear();
        }
        for (index, record) in world.entities.iter().enumerate() {
            if !record.status.is_closed() {
                world.types[record.type_index]
                    .living
                    .insert(EntityId(index as u64));
            }
        }
        world.resources = resources;
        world.events.clear();
        world.next_event = snapshot.next_event;
        world.last_tick = snapshot.tick;
        self.log.clear();
        self.dropped = 0;
        self.tick = snapshot.tick;
        self.stopped = None;
        Ok(())
    }
}

/// Every registered type is listed once, with its registered property names in order.
fn check_types(world: &World, snapshot: &Snapshot) -> Result<(), RestoreError> {
    let mut seen = vec![false; world.types.len()];
    for saved in &snapshot.types {
        let index = *world
            .type_index
            .get(&saved.name)
            .ok_or_else(|| RestoreError::UnknownType(saved.name.clone()))?;
        if std::mem::replace(&mut seen[index], true) {
            return Err(RestoreError::DuplicateType(saved.name.clone()));
        }
        let properties = &world.types[index].definition.properties;
        if !properties.iter().map(|p| &p.name).eq(&saved.properties) {
            return Err(RestoreError::PropertiesDiffer(saved.name.clone()));
        }
    }
    match seen.iter().position(|seen| !seen) {
        Some(index) => Err(RestoreError::MissingType(
            world.types[index].definition.name.clone(),
        )),
        None => Ok(()),
    }
}

/// Fresh tables and records, with every value checked as a property would be.
fn build_entities(
    world: &World,
    snapshot: &Snapshot,
) -> Result<(Vec<Table>, Vec<Record>), RestoreError> {
    let count = snapshot.entities.len() as u64;
    let mut tables: Vec<Table> = world
        .types
        .iter()
        .map(|entry| Table::new(entry.definition.properties.iter().map(|p| &p.value_type)))
        .collect();
    let mut records = Vec::with_capacity(snapshot.entities.len());
    for (index, saved) in snapshot.entities.iter().enumerate() {
        let entity = EntityId(index as u64);
        let type_index = *world
            .type_index
            .get(&saved.entity_type)
            .ok_or_else(|| RestoreError::UnknownType(saved.entity_type.clone()))?;
        let properties = &world.types[type_index].definition.properties;
        if saved.values.len() != properties.len() {
            return Err(RestoreError::WrongValueCount(entity));
        }
        if saved.created_at > snapshot.tick {
            return Err(RestoreError::CreatedLate {
                entity,
                created_at: saved.created_at,
                tick: snapshot.tick,
            });
        }
        for (property, value) in properties.iter().zip(&saved.values) {
            // Existence only: a reference to an ended entity is fine.
            check_value_with(property, value, |id| {
                if id.0 < count {
                    Ok(())
                } else {
                    Err(ValueError::ReferenceNotFound)
                }
            })
            .map_err(|reason| RestoreError::InvalidValue {
                entity,
                property: property.name.clone(),
                reason,
            })?;
        }
        records.push(Record {
            type_index,
            row: tables[type_index].push_row(saved.values.iter()),
            created_at: saved.created_at,
            status: saved.status,
        });
    }
    Ok((tables, records))
}

/// Every registered resource, listed once, with sound stocks and flows.
fn build_resources(
    world: &World,
    snapshot: &Snapshot,
    records: &[Record],
) -> Result<Vec<ResourceEntry>, RestoreError> {
    let mut resources: Vec<_> = world.resources.iter().map(ResourceEntry::emptied).collect();
    let mut seen = vec![false; resources.len()];
    for saved in &snapshot.resources {
        let index = *world
            .resource_index
            .get(&saved.name)
            .ok_or_else(|| RestoreError::UnknownResource(saved.name.clone()))?;
        if std::mem::replace(&mut seen[index], true) {
            return Err(RestoreError::DuplicateResource(saved.name.clone()));
        }
        if !saved.stocks.is_empty() && !world.resources[index].definition.storable {
            return Err(RestoreError::NotStorable(saved.name.clone()));
        }
        let entry = &mut resources[index];
        let mut total = 0_i128;
        let mut last = None;
        for &(entity, amount) in &saved.stocks {
            let bad = |entity| RestoreError::BadStock {
                resource: saved.name.clone(),
                entity,
            };
            let Some(record) = usize::try_from(entity.0)
                .ok()
                .and_then(|index| records.get(index))
            else {
                return Err(RestoreError::UnknownEntity(entity));
            };
            if amount <= 0 || last.is_some_and(|last| entity <= last) {
                return Err(bad(entity));
            }
            if record.status.is_closed() {
                return Err(RestoreError::HeldByClosed {
                    resource: saved.name.clone(),
                    entity,
                });
            }
            last = Some(entity);
            total += i128::from(amount);
            entry.set(entity, amount);
        }
        if saved.inflows < 0 || saved.outflows < 0 {
            return Err(RestoreError::NegativeFlow(saved.name.clone()));
        }
        let expected = i128::from(saved.inflows) - i128::from(saved.outflows);
        if total != expected {
            return Err(RestoreError::Stocks(StockMismatch {
                resource: saved.name.clone(),
                expected: expected.clamp(i64::MIN.into(), i64::MAX.into()) as i64,
                actual: total,
            }));
        }
        entry.flow = StockFlow {
            inflows: saved.inflows,
            outflows: saved.outflows,
        };
    }
    match seen.iter().position(|seen| !seen) {
        Some(index) => Err(RestoreError::MissingResource(
            world.resources[index].definition.name.clone(),
        )),
        None => Ok(resources),
    }
}
