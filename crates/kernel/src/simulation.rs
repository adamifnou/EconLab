//! The scheduler: advances a world one tick at a time, in a fixed order.

use std::collections::{BTreeSet, VecDeque};
use std::mem;
use std::ops::Deref;

use crate::error::{ScheduleError, StepError, StockMismatch, TransactionError};
use crate::random::Random;
use crate::schema::EntityId;
use crate::transaction::{Event, EventId, Transaction, TransactionInfo};
use crate::world::World;
use serde::{Deserialize, Serialize};

/// The length of one tick and the longer periods, in ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub unit: String,
    pub periods: Vec<Period>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
    pub(crate) tick: u64,
    seed: u64,
    /// Events of earlier ticks, moved out of the world as a tick starts.
    pub(crate) log: VecDeque<Event>,
    /// How many completed ticks of untaken events to keep; `None` keeps all.
    retain: Option<u64>,
    /// Untaken events dropped by retention since the simulation started (or was restored).
    pub(crate) dropped: u64,
    /// The failure that stopped the simulation; every later step returns it.
    pub(crate) stopped: Option<StepError>,
}

/// A process with its period length resolved, in the order it runs within a tick.
struct Planned {
    length: u64,
    process: Process,
}

/// What a process sees: the world to read, and transactions at the current tick.
///
/// `events()` through a tick holds only the current tick's events so far, whether or not
/// the host has taken earlier ones.
pub struct Tick<'a> {
    world: &'a mut World,
    number: u64,
    seed: u64,
    process: &'a str,
}

impl Simulation {
    /// The (phase, process name) of every process, in the order they run within a tick.
    pub fn processes(&self) -> Vec<(&str, &str)> {
        let plan = self.plan.iter();
        plan.map(|p| (&*p.process.phase, &*p.process.name))
            .collect()
    }

    pub fn start(
        mut world: World,
        schedule: Schedule,
        seed: u64,
    ) -> Result<Simulation, ScheduleError> {
        let Schedule {
            calendar,
            phases,
            processes,
        } = schedule;
        if calendar.unit.is_empty() {
            return Err(ScheduleError::EmptyUnit);
        }
        let mut periods = BTreeSet::from([calendar.unit.as_str()]);
        for period in &calendar.periods {
            if period.name.is_empty() {
                return Err(ScheduleError::EmptyPeriodName);
            }
            if !periods.insert(&period.name) {
                return Err(ScheduleError::DuplicatePeriod(period.name.clone()));
            }
            if period.ticks == 0 {
                return Err(ScheduleError::ZeroLength(period.name.clone()));
            }
        }
        let mut names = BTreeSet::new();
        for phase in &phases {
            if phase.is_empty() {
                return Err(ScheduleError::EmptyPhaseName);
            }
            if !names.insert(phase) {
                return Err(ScheduleError::DuplicatePhase(phase.clone()));
            }
        }
        let mut names = BTreeSet::new();
        let mut plan = Vec::with_capacity(processes.len());
        for process in processes {
            if process.name.is_empty() {
                return Err(ScheduleError::EmptyProcessName);
            }
            if !names.insert(process.name.clone()) {
                return Err(ScheduleError::DuplicateProcess(process.name));
            }
            let Some(phase) = phases.iter().position(|p| *p == process.phase) else {
                return Err(ScheduleError::UnknownPhase {
                    process: process.name,
                    phase: process.phase,
                });
            };
            let length = if process.every == calendar.unit {
                1
            } else if let Some(period) = calendar.periods.iter().find(|p| p.name == process.every) {
                period.ticks
            } else {
                return Err(ScheduleError::UnknownPeriod {
                    process: process.name,
                    period: process.every,
                });
            };
            if process.offset >= length {
                return Err(ScheduleError::OffsetTooLarge {
                    process: process.name,
                    offset: process.offset,
                    length,
                });
            }
            plan.push((phase, Planned { length, process }));
        }
        if world.last_tick > 0 {
            return Err(ScheduleError::AlreadyRan {
                last: world.last_tick,
            });
        }
        plan.sort_by_key(|(phase, _)| *phase); // stable: listed order holds within a phase
        close_tick(&mut world, 0).map_err(|error| match error {
            CloseError::Stocks(mismatch) => ScheduleError::Stocks(mismatch),
            CloseError::Refused(error) => ScheduleError::Refused(error),
        })?;
        Ok(Simulation {
            world,
            plan: plan.into_iter().map(|(_, planned)| planned).collect(),
            tick: 0,
            seed,
            log: VecDeque::new(),
            retain: None,
            dropped: 0,
            stopped: None,
        })
    }

    /// Runs one tick and returns its number.
    pub fn step(&mut self) -> Result<u64, StepError> {
        if let Some(error) = &self.stopped {
            return Err(error.clone());
        }
        let result = self.run_tick();
        if let Err(error) = &result {
            self.stopped = Some(error.clone());
        }
        result
    }

    fn run_tick(&mut self) -> Result<u64, StepError> {
        let number = self.tick + 1;
        self.log.extend(self.world.events.drain(..));
        if let Some(keep) = self.retain {
            let oldest = number.saturating_sub(keep);
            while self.log.front().is_some_and(|e| e.info.tick < oldest) {
                self.log.pop_front();
                self.dropped += 1;
            }
        }
        for Planned { length, process } in &self.plan {
            if number % length != process.offset {
                continue;
            }
            let mut tick = Tick {
                world: &mut self.world,
                number,
                seed: self.seed,
                process: &process.name,
            };
            (process.run)(&mut tick).map_err(|error| StepError::Process {
                tick: number,
                phase: process.phase.clone(),
                process: process.name.clone(),
                reason: error.to_string(),
            })?;
        }
        close_tick(&mut self.world, number).map_err(|error| match error {
            CloseError::Stocks(mismatch) => StepError::Stocks {
                tick: number,
                mismatch,
            },
            CloseError::Refused(error) => StepError::Refused {
                tick: number,
                error,
            },
        })?;
        self.tick = number;
        Ok(number)
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The last completed tick; 0 after start.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Keeps untaken events of only the last `ticks` completed ticks (and the current one),
    /// from the start of the next tick; `None` keeps all. The setting survives a restore of the
    /// same simulation, but checkpoints do not save it.
    pub fn retain_events(&mut self, ticks: Option<u64>) {
        self.retain = ticks;
    }

    /// How many untaken events retention has dropped since the simulation started or was last
    /// restored.
    pub fn dropped_events(&self) -> u64 {
        self.dropped
    }

    /// Hands over every event not yet taken, oldest first. `world().events()` holds only the
    /// latest tick's untaken events, since earlier ones move to a private log as a tick starts.
    pub fn take_events(&mut self) -> Vec<Event> {
        let mut events = Vec::from(mem::take(&mut self.log));
        events.append(&mut self.world.events);
        events
    }
}

enum CloseError {
    Stocks(StockMismatch),
    Refused(TransactionError),
}

/// Expires all non-storable stock in one transaction (a tick with none records nothing), then checks stocks.
fn close_tick(world: &mut World, tick: u64) -> Result<(), CloseError> {
    let info = TransactionInfo {
        kind: "expire".to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    };
    if let Err(refused) = expire_all(world, info) {
        // Unexpired stock behind a refusal is a corrupted amount: report that first.
        world.check_stocks().map_err(CloseError::Stocks)?;
        return Err(CloseError::Refused(refused));
    }
    world.check_stocks().map_err(CloseError::Stocks)
}

fn expire_all(world: &mut World, info: TransactionInfo) -> Result<(), TransactionError> {
    let mut tx = world.begin(info)?;
    tx.expire();
    match tx.commit() {
        // The ordinary "none to expire" case.
        Ok(_) | Err(TransactionError::NothingToCommit) => Ok(()),
        Err(error) => Err(error),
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

    /// The random stream `stream` of this process at this tick. Asking for the same stream twice
    /// in one run of the process starts the same numbers again.
    pub fn random(&self, stream: &str) -> Random {
        self.random_at(stream, self.number)
    }

    /// The random stream `stream` of this process as it starts at tick `number`: asking at the
    /// same `number` on later ticks gives the same numbers, so a draw can hold over many ticks.
    pub fn random_at(&self, stream: &str, number: u64) -> Random {
        Random::keyed(self.seed, self.process, stream, number)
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
