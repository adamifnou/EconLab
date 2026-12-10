//! The scheduler: advances a world one tick at a time, in a fixed order.

use std::ops::Deref;

use crate::error::{ScheduleError, StepError, TransactionError};
use crate::schema::EntityId;
use crate::transaction::{Event, EventId, Transaction, TransactionInfo};
use crate::world::World;

/// The length of one tick and the longer periods, in ticks.
#[derive(Debug, Clone, PartialEq)]
pub struct Calendar {
    pub unit: String,
    pub periods: Vec<Period>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Period {
    pub name: String,
    pub ticks: u64,
}

type ProcessFn = dyn Fn(&mut Tick<'_>) -> Result<(), Box<dyn std::error::Error>>;

/// A named function in one phase. It keeps no state: what it must remember goes into the world.
pub struct Process {
    pub name: String,
    pub phase: String,
    pub every: String,
    pub offset: u64,
    pub run: Box<ProcessFn>,
}

pub struct Schedule {
    pub calendar: Calendar,
    pub phases: Vec<String>,
    pub processes: Vec<Process>,
}

/// A world driven tick by tick by its schedule.
pub struct Simulation {
    pub(crate) world: World,
    plan: Vec<Planned>,
    tick: u64,
}

/// A process with its period length resolved, in the order it runs within a tick.
struct Planned {
    length: u64,
    process: Process,
}

/// What a process sees: the world to read, and transactions at the current tick.
pub struct Tick<'a> {
    world: &'a mut World,
    number: u64,
}

impl Simulation {
    pub fn start(world: World, schedule: Schedule) -> Result<Simulation, ScheduleError> {
        let Schedule {
            calendar,
            phases,
            processes,
        } = schedule;
        // shortcut: a process with an unknown phase or period is dropped, until start refuses it.
        let mut plan: Vec<(usize, Planned)> = processes
            .into_iter()
            .filter_map(|process| {
                let phase = phases.iter().position(|p| *p == process.phase)?;
                let length = if process.every == calendar.unit {
                    1
                } else {
                    calendar
                        .periods
                        .iter()
                        .find(|p| p.name == process.every)?
                        .ticks
                };
                Some((phase, Planned { length, process }))
            })
            .collect();
        plan.sort_by_key(|(phase, _)| *phase); // stable: listed order holds within a phase
        Ok(Simulation {
            world,
            plan: plan.into_iter().map(|(_, planned)| planned).collect(),
            tick: 0,
        })
    }

    /// Runs one tick and returns its number.
    pub fn step(&mut self) -> Result<u64, StepError> {
        let number = self.tick + 1;
        for Planned { length, process } in &self.plan {
            if number % length != process.offset {
                continue;
            }
            let mut tick = Tick {
                world: &mut self.world,
                number,
            };
            (process.run)(&mut tick).map_err(|error| StepError::Process {
                tick: number,
                phase: process.phase.clone(),
                process: process.name.clone(),
                reason: error.to_string(),
            })?;
        }
        self.tick = number;
        Ok(number)
    }

    /// The last completed tick; 0 after start.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        self.world.take_events()
    }
}

impl Deref for Tick<'_> {
    type Target = World;

    fn deref(&self) -> &World {
        self.world
    }
}

impl Tick<'_> {
    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn begin(
        &mut self,
        kind: &str,
        source: Option<EntityId>,
        related: &[EntityId],
        causes: &[EventId],
    ) -> Result<Transaction<'_>, TransactionError> {
        self.world.begin(TransactionInfo {
            kind: kind.to_string(),
            tick: self.number,
            source,
            related: related.to_vec(),
            causes: causes.to_vec(),
        })
    }
}
