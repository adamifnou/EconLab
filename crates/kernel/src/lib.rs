//! Engine kernel: economy-agnostic.

mod schema;
mod store;
mod world;

pub use schema::{
    EntityError, EntityId, EntityType, Property, RegistrationError, Status, Value, ValueError,
    ValueType,
};
pub use world::World;

/// The engine version a Model Manifest declares: this package's Cargo version.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
