//! Entity type definitions: what a model declares before creating entities.

/// Opaque identifier issued by a `World`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntityId(pub(crate) u64);

#[derive(Debug, Clone, PartialEq)]
pub struct EntityType {
    pub name: String,
    pub version: u32,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub name: String,
    pub value_type: ValueType,
    pub optional: bool,
    pub default: Value,
    pub unit: Option<String>,
    pub mutable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValueType {
    Boolean,
    Integer { min: Option<i64>, max: Option<i64> },
    Float { min: Option<f64>, max: Option<f64> },
    String,
    Enumeration { allowed: Vec<String> },
    Reference,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Enumeration(String),
    Reference(EntityId),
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Created,
    Active,
    Inactive,
    Ended,
    Archived,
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
}

impl Status {
    /// Ended and archived entities stay readable but are frozen.
    pub(crate) fn is_closed(self) -> bool {
        matches!(self, Status::Ended | Status::Archived)
    }

    pub(crate) fn can_become(self, next: Status) -> bool {
        use Status::{Active, Archived, Created, Ended, Inactive};
        matches!(
            (self, next),
            (Created, Active | Ended)
                | (Active, Inactive | Ended)
                | (Inactive, Active | Ended)
                | (Ended, Archived)
        )
    }
}
