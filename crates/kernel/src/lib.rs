//! Engine kernel: economy-agnostic.

mod error;
mod random;
mod resource;
mod schema;
mod simulation;
mod snapshot;
mod store;
mod transaction;
mod world;

pub use error::{
    EntityError, RandomError, RegistrationError, ResourceError, RestoreError, ScheduleError,
    StepError, StockMismatch, TransactionError, ValueError,
};
pub use random::{Random, hash_text};
pub use resource::{Resource, ResourceNature, StockFlow};
pub use schema::{Between, DefaultValue, EntityId, EntityType, Property, Status, Value, ValueType};
pub use simulation::{Calendar, Period, Process, Schedule, Simulation, Tick};
pub use snapshot::Snapshot;
pub use transaction::{Change, Event, EventId, Transaction, TransactionInfo};
pub use world::{Invariant, World};

/// The engine's version: this package's Cargo version.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
