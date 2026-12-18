//! Typed errors for refused operations, with plain-English messages.

use std::fmt;

use crate::schema::{EntityId, Status};
use crate::transaction::EventId;

#[derive(Debug, Clone, PartialEq)]
pub enum RandomError {
    EmptyRange { min: i64, max: i64 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValueError {
    NullNotAllowed,
    WrongType,
    NotFinite,
    OutOfRange,
    NotAllowed,
    ReferenceNotFound,
    ReferenceClosed,
    ReferenceDefault,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RegistrationError {
    EmptyTypeName,
    DuplicateTypeName(String),
    EmptyPropertyName,
    DuplicatePropertyName(String),
    MinimumAboveMaximum(String),
    NonFiniteBound(String),
    NoEnumerationValues(String),
    DuplicateEnumerationValue(String),
    InvalidDefault {
        property: String,
        reason: ValueError,
    },
    /// A ranged default that cannot hold: low above high, outside the bounds, or not an integer.
    InvalidRange {
        entity_type: String,
        property: String,
    },
    EmptyResourceName,
    DuplicateResourceName(String),
    /// The string is the resource.
    EmptyUnit(String),
    EmptyInvariantName,
    DuplicateInvariant(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntityError {
    UnknownType(String),
    UnknownProperty(String),
    UnknownEntity(EntityId),
    DuplicateProperty(String),
    ImmutableProperty(String),
    InvalidValue {
        property: String,
        reason: ValueError,
    },
    InvalidTransition {
        from: Status,
        to: Status,
    },
    EntityClosed(EntityId),
    /// Ending refused; the first resource held, in registration order.
    HoldsStock {
        entity: EntityId,
        resource: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResourceError {
    UnknownResource(String),
    UnknownEntity(EntityId),
    EntityClosed(EntityId),
    AmountNotPositive(i64),
    /// A transfer to itself.
    SameEntity(EntityId),
    NotTransferable(String),
    NotTransformable(String),
    NoInputs,
    NoOutputs,
    /// Twice on the same side of a transform.
    DuplicateResource(String),
    NotEnough {
        entity: EntityId,
        resource: String,
        held: i64,
        needed: i64,
    },
    /// The resource.
    Overflow(String),
}

/// A resource whose stocks do not sum to its inflows minus outflows.
#[derive(Debug, Clone, PartialEq)]
pub struct StockMismatch {
    pub resource: String,
    pub expected: i64,
    pub actual: i128,
}

/// Why a transaction was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionError {
    EmptyKind,
    TickInPast {
        last: u64,
        given: u64,
    },
    /// A source or related entity.
    UnknownEntity(EntityId),
    UnknownCause(EventId),
    NothingToCommit,
    /// The first refused operation.
    Refused(EntityError),
    /// The first refused stock operation.
    ResourceRefused(ResourceError),
    /// A later tick while non-storable stock remains; the first such resource.
    Unexpired(String),
    /// The first failing check and its reason.
    Invariant {
        name: String,
        reason: String,
    },
}

/// Why a schedule was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum ScheduleError {
    EmptyUnit,
    EmptyPeriodName,
    /// Including one named like the unit.
    DuplicatePeriod(String),
    /// The period.
    ZeroLength(String),
    EmptyPhaseName,
    DuplicatePhase(String),
    EmptyProcessName,
    DuplicateProcess(String),
    UnknownPhase {
        process: String,
        phase: String,
    },
    UnknownPeriod {
        process: String,
        period: String,
    },
    OffsetTooLarge {
        process: String,
        offset: u64,
        length: u64,
    },
    /// The world's last committed tick.
    AlreadyRan {
        last: u64,
    },
    /// Closing tick 0.
    Stocks(StockMismatch),
    /// Closing tick 0: a check refused the expiry.
    Refused(TransactionError),
}

/// Why a step failed.
#[derive(Debug, Clone, PartialEq)]
pub enum StepError {
    /// A process returned an error.
    Process {
        tick: u64,
        phase: String,
        process: String,
        reason: String,
    },
    /// Closing the tick found a mismatch.
    Stocks { tick: u64, mismatch: StockMismatch },
    /// Closing the tick: a check refused the expiry.
    Refused { tick: u64, error: TransactionError },
}

/// Why a snapshot cannot be restored.
#[derive(Debug, Clone, PartialEq)]
pub enum RestoreError {
    UnknownType(String),
    MissingType(String),
    DuplicateType(String),
    /// The snapshot's property names differ from the registered type's, or their order.
    PropertiesDiffer(String),
    UnknownResource(String),
    MissingResource(String),
    DuplicateResource(String),
    UnknownEntity(EntityId),
    /// An entity does not have one value per property of its type.
    WrongValueCount(EntityId),
    InvalidValue {
        entity: EntityId,
        property: String,
        reason: ValueError,
    },
    CreatedLate {
        entity: EntityId,
        created_at: u64,
        tick: u64,
    },
    /// A listed stock is not above zero, or its entity does not come after the one before.
    BadStock {
        resource: String,
        entity: EntityId,
    },
    NegativeFlow(String),
    NotStorable(String),
    HeldByClosed {
        resource: String,
        entity: EntityId,
    },
    Stocks(StockMismatch),
    /// The saved tick or next event number is above `i64::MAX`.
    NumberTooBig {
        what: &'static str,
        number: u64,
    },
}

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownType(name) => write!(f, "entity type {name} is not registered"),
            Self::MissingType(name) => write!(f, "entity type {name} is not in the snapshot"),
            Self::DuplicateType(name) => write!(f, "entity type {name} is in the snapshot twice"),
            Self::PropertiesDiffer(name) => {
                write!(
                    f,
                    "the properties of entity type {name} are not the registered ones"
                )
            }
            Self::UnknownResource(name) => write!(f, "resource {name} is not registered"),
            Self::MissingResource(name) => write!(f, "resource {name} is not in the snapshot"),
            Self::DuplicateResource(name) => write!(f, "resource {name} is in the snapshot twice"),
            Self::UnknownEntity(id) => write!(f, "entity {} is not in the snapshot", id.0),
            Self::WrongValueCount(id) => {
                write!(f, "entity {} does not have one value per property", id.0)
            }
            Self::InvalidValue {
                entity,
                property,
                reason,
            } => write!(
                f,
                "entity {} has an invalid value for property {property}: {reason}",
                entity.0
            ),
            Self::CreatedLate {
                entity,
                created_at,
                tick,
            } => write!(
                f,
                "entity {} was created at tick {created_at}, after the saved tick {tick}",
                entity.0
            ),
            Self::BadStock { resource, entity } => write!(
                f,
                "the stock of {resource} held by entity {} is not above zero or is out of order",
                entity.0
            ),
            Self::NegativeFlow(resource) => {
                write!(f, "the flows of resource {resource} are negative")
            }
            Self::NotStorable(resource) => {
                write!(
                    f,
                    "resource {resource} cannot be stored, yet the snapshot holds some"
                )
            }
            Self::HeldByClosed { resource, entity } => {
                write!(f, "entity {} has ended but holds {resource}", entity.0)
            }
            Self::Stocks(mismatch) => write!(f, "{mismatch}"),
            Self::NumberTooBig { what, number } => {
                write!(f, "the saved {what} {number} is above {}", i64::MAX)
            }
        }
    }
}

impl std::error::Error for RestoreError {}

impl From<EntityError> for TransactionError {
    fn from(error: EntityError) -> Self {
        Self::Refused(error)
    }
}

impl From<ResourceError> for TransactionError {
    fn from(error: ResourceError) -> Self {
        Self::ResourceRefused(error)
    }
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NullNotAllowed => "null is not allowed for a required property",
            Self::WrongType => "the value has the wrong type for this property",
            Self::NotFinite => "floating-point values must be finite",
            Self::OutOfRange => "the value is outside the property's minimum and maximum",
            Self::NotAllowed => "the value is not one of the enumeration's allowed values",
            Self::ReferenceNotFound => "the referenced entity does not exist",
            Self::ReferenceClosed => "the referenced entity has ended or been archived",
            Self::ReferenceDefault => "the default of a reference property must be null",
        })
    }
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTypeName => write!(f, "an entity type needs a name"),
            Self::DuplicateTypeName(name) => write!(f, "entity type {name} is already registered"),
            Self::EmptyPropertyName => write!(f, "a property needs a name"),
            Self::DuplicatePropertyName(name) => write!(f, "property {name} is declared twice"),
            Self::MinimumAboveMaximum(name) => {
                write!(f, "property {name} has a minimum above its maximum")
            }
            Self::NonFiniteBound(name) => {
                write!(f, "property {name} has a bound that is not finite")
            }
            Self::NoEnumerationValues(name) => {
                write!(f, "enumeration property {name} has no allowed values")
            }
            Self::DuplicateEnumerationValue(name) => {
                write!(f, "enumeration property {name} lists a value twice")
            }
            Self::InvalidDefault { property, reason } => {
                write!(f, "the default of property {property} is invalid: {reason}")
            }
            Self::InvalidRange {
                entity_type,
                property,
            } => write!(
                f,
                "the range default of property {property} of type {entity_type} must run low to high inside the bounds of an integer property"
            ),
            Self::EmptyResourceName => write!(f, "a resource needs a name"),
            Self::DuplicateResourceName(name) => {
                write!(f, "resource {name} is already registered")
            }
            Self::EmptyUnit(name) => write!(f, "resource {name} needs a unit"),
            Self::EmptyInvariantName => write!(f, "an invariant needs a name"),
            Self::DuplicateInvariant(name) => write!(f, "invariant {name} is already registered"),
        }
    }
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownResource(name) => write!(f, "resource {name} is not registered"),
            Self::UnknownEntity(id) => write!(f, "entity {} does not exist", id.0),
            Self::EntityClosed(id) => write!(f, "entity {} has ended and cannot change", id.0),
            Self::SameEntity(id) => write!(f, "entity {} cannot transfer to itself", id.0),
            Self::NotTransferable(name) => write!(f, "resource {name} cannot be transferred"),
            Self::NotTransformable(name) => write!(f, "resource {name} cannot be transformed"),
            Self::NoInputs => write!(f, "a transform needs at least one input"),
            Self::NoOutputs => write!(f, "a transform needs at least one output"),
            Self::DuplicateResource(name) => {
                write!(
                    f,
                    "resource {name} is listed twice on the same side of a transform"
                )
            }
            Self::AmountNotPositive(amount) => {
                write!(f, "an amount must be above zero, not {amount}")
            }
            Self::NotEnough {
                entity,
                resource,
                held,
                needed,
            } => write!(
                f,
                "entity {} holds {held} of {resource} but {needed} are needed",
                entity.0
            ),
            Self::Overflow(name) => write!(f, "the total inflows of {name} would overflow"),
        }
    }
}

impl fmt::Display for StockMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the stocks of {} add up to {} but its flows say {}",
            self.resource, self.actual, self.expected
        )
    }
}

impl fmt::Display for EntityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownType(name) => write!(f, "entity type {name} is not registered"),
            Self::UnknownProperty(name) => write!(f, "there is no property named {name}"),
            Self::UnknownEntity(id) => write!(f, "entity {} does not exist", id.0),
            Self::DuplicateProperty(name) => write!(f, "property {name} was given twice"),
            Self::ImmutableProperty(name) => write!(f, "property {name} cannot be changed"),
            Self::InvalidValue { property, reason } => {
                write!(f, "invalid value for property {property}: {reason}")
            }
            Self::InvalidTransition { from, to } => {
                write!(f, "an entity cannot go from {from:?} to {to:?}")
            }
            Self::EntityClosed(id) => write!(f, "entity {} has ended and cannot be changed", id.0),
            Self::HoldsStock { entity, resource } => write!(
                f,
                "entity {} still holds {resource}, so it cannot end until the stock is removed or transferred",
                entity.0
            ),
        }
    }
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKind => write!(f, "a transaction needs a kind"),
            Self::TickInPast { last, given } => write!(
                f,
                "tick {given} is earlier than the last committed tick {last}"
            ),
            Self::UnknownEntity(id) => {
                write!(f, "the source or related entity {} does not exist", id.0)
            }
            Self::UnknownCause(id) => write!(f, "cause {} is not a committed event", id.0),
            Self::NothingToCommit => write!(f, "the transaction made no changes"),
            Self::Refused(error) => write!(f, "an operation was refused: {error}"),
            Self::Unexpired(name) => write!(
                f,
                "a later tick cannot begin while {name} is still held: expire it first"
            ),
            Self::ResourceRefused(error) => write!(f, "a stock operation was refused: {error}"),
            Self::Invariant { name, reason } => {
                write!(f, "invariant {name} refused the transaction: {reason}")
            }
        }
    }
}

impl fmt::Display for RandomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange { min, max } => {
                write!(
                    f,
                    "no whole number lies between {min} and {max}: the minimum is above the maximum"
                )
            }
        }
    }
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyUnit => write!(f, "the calendar needs a name for the length of one tick"),
            Self::EmptyPeriodName => write!(f, "a period needs a name"),
            Self::DuplicatePeriod(name) => {
                write!(
                    f,
                    "period {name} is declared twice or is named like the unit"
                )
            }
            Self::ZeroLength(name) => write!(f, "period {name} must be at least one tick long"),
            Self::EmptyPhaseName => write!(f, "a phase needs a name"),
            Self::DuplicatePhase(name) => write!(f, "phase {name} is listed twice"),
            Self::EmptyProcessName => write!(f, "a process needs a name"),
            Self::DuplicateProcess(name) => write!(f, "process {name} is listed twice"),
            Self::UnknownPhase { process, phase } => {
                write!(
                    f,
                    "process {process} belongs to phase {phase}, which is not listed"
                )
            }
            Self::UnknownPeriod { process, period } => write!(
                f,
                "process {process} runs every {period}, which is neither the unit nor a period"
            ),
            Self::OffsetTooLarge {
                process,
                offset,
                length,
            } => write!(
                f,
                "process {process} has offset {offset}, which is not below its period's length {length}"
            ),
            Self::AlreadyRan { last } => write!(
                f,
                "the world already has a transaction at tick {last}; only tick 0 may be set up"
            ),
            Self::Stocks(mismatch) => write!(f, "closing tick 0 failed: {mismatch}"),
            Self::Refused(error) => write!(f, "closing tick 0 was refused: {error}"),
        }
    }
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Process {
                tick,
                phase,
                process,
                reason,
            } => write!(
                f,
                "process {process} in phase {phase} failed at tick {tick}: {reason}"
            ),
            Self::Stocks { tick, mismatch } => {
                write!(f, "closing tick {tick} failed: {mismatch}")
            }
            Self::Refused { tick, error } => {
                write!(f, "closing tick {tick} was refused: {error}")
            }
        }
    }
}

impl std::error::Error for RandomError {}
impl std::error::Error for ScheduleError {}
impl std::error::Error for StepError {}
impl std::error::Error for ValueError {}
impl std::error::Error for RegistrationError {}
impl std::error::Error for EntityError {}
impl std::error::Error for ResourceError {}
impl std::error::Error for StockMismatch {}
impl std::error::Error for TransactionError {}
