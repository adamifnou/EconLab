//! Copying a simulation's state out and putting it back.

use crate::error::{RestoreError, StepError};
use crate::resource::StockFlow;
use crate::schema::{EntityId, Status, Value};
use crate::simulation::Simulation;
use crate::store::Table;
use crate::world::Record;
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
        let world = &self.world;
        let mut tables: Vec<Table> = world
            .types
            .iter()
            .map(|entry| Table::new(entry.definition.properties.iter().map(|p| &p.value_type)))
            .collect();
        let mut records = Vec::with_capacity(snapshot.entities.len());
        for (index, saved) in snapshot.entities.iter().enumerate() {
            let type_index = *world
                .type_index
                .get(&saved.entity_type)
                .ok_or_else(|| RestoreError::UnknownType(saved.entity_type.clone()))?;
            if saved.values.len() != world.types[type_index].definition.properties.len() {
                return Err(RestoreError::WrongValueCount(EntityId(index as u64)));
            }
            records.push(Record {
                type_index,
                row: tables[type_index].push_row(saved.values.iter()),
                created_at: saved.created_at,
                status: saved.status,
            });
        }
        let mut resources: Vec<_> = world
            .resources
            .iter()
            .map(|entry| entry.emptied())
            .collect();
        for saved in &snapshot.resources {
            let index = *world
                .resource_index
                .get(&saved.name)
                .ok_or_else(|| RestoreError::UnknownResource(saved.name.clone()))?;
            let entry = &mut resources[index];
            entry.flow = StockFlow {
                inflows: saved.inflows,
                outflows: saved.outflows,
            };
            for &(entity, amount) in &saved.stocks {
                if entity.0 >= records.len() as u64 {
                    return Err(RestoreError::UnknownEntity(entity));
                }
                entry.set(entity, amount);
            }
        }

        let world = &mut self.world;
        for (entry, table) in world.types.iter_mut().zip(tables) {
            entry.table = table;
        }
        world.entities = records;
        world.resources = resources;
        world.events.clear();
        world.next_event = snapshot.next_event;
        world.last_tick = snapshot.tick;
        self.log.clear();
        self.tick = snapshot.tick;
        self.stopped = None;
        Ok(())
    }
}
