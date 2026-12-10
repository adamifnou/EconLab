//! Entity type definitions: what a model declares before creating entities.

use serde::{Deserialize, Serialize};

/// Opaque identifier issued by a `World`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(pub(crate) u64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityType {
    pub name: String,
    pub version: u32,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Property {
    pub name: String,
    pub value_type: ValueType,
    pub optional: bool,
    pub default: Value,
    pub unit: Option<String>,
    pub mutable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValueType {
    Boolean,
    Integer { min: Option<i64>, max: Option<i64> },
    Float { min: Option<f64>, max: Option<f64> },
    String,
    Enumeration { allowed: Vec<String> },
    Reference,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Enumeration(String),
    Reference(EntityId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Created,
    Active,
    Inactive,
    Ended,
    Archived,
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
