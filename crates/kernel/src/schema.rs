//! Entity type definitions: what a model declares before creating entities.

use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{self, DeserializeSeed, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// Opaque identifier issued by a `World`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityId(pub(crate) u64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityType {
    pub name: String,
    pub version: u32,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Property {
    pub name: String,
    pub value_type: ValueType,
    pub optional: bool,
    pub default: DefaultValue,
    #[serde(deserialize_with = "Option::deserialize")]
    pub unit: Option<String>,
    pub mutable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ValueType {
    Boolean,
    Integer {
        #[serde(deserialize_with = "Option::deserialize")]
        min: Option<i64>,
        #[serde(deserialize_with = "Option::deserialize")]
        max: Option<i64>,
    },
    Float {
        #[serde(deserialize_with = "Option::deserialize")]
        min: Option<f64>,
        #[serde(deserialize_with = "Option::deserialize")]
        max: Option<f64>,
    },
    String,
    Enumeration {
        allowed: Vec<String>,
    },
    Reference,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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

/// What a property holds when a new entity is not given it: one value, or a whole number drawn
/// per entity from `low` to `high`, both included.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(into = "Wire")]
pub enum DefaultValue {
    Fixed(Value),
    Between { low: i64, high: i64 },
}

impl From<Value> for DefaultValue {
    fn from(value: Value) -> Self {
        Self::Fixed(value)
    }
}

/// A whole number from `low` to `high`, both included.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Between {
    pub low: i64,
    pub high: i64,
}

/// The file shape on writing: a fixed default writes exactly as a `Value` does.
#[derive(Serialize)]
#[serde(untagged)]
enum Wire {
    Fixed(Value),
    Between {
        #[serde(rename = "Between")]
        between: Between,
    },
}

impl From<DefaultValue> for Wire {
    fn from(value: DefaultValue) -> Self {
        match value {
            DefaultValue::Fixed(value) => Self::Fixed(value),
            DefaultValue::Between { low, high } => Self::Between {
                between: Between { low, high },
            },
        }
    }
}

impl DefaultValue {
    /// Reads the rest of a map whose first key is already taken (`None` if it is empty), for readers
    /// that handle keys of their own and leave the others here.
    pub fn read_map<'de, A: MapAccess<'de>>(
        first: Option<String>,
        mut map: A,
    ) -> Result<Self, A::Error> {
        if first.as_deref() != Some("Between") {
            return Value::deserialize(MapAccessDeserializer::new(Replay { first, rest: map }))
                .map(Self::Fixed);
        }
        let Between { low, high } = map.next_value()?;
        match map.next_key::<String>()? {
            None => Ok(Self::Between { low, high }),
            Some(extra) => Err(de::Error::custom(format_args!("unknown field `{extra}`"))),
        }
    }
}

/// Reading looks at the first key: `Between` is ours, anything else is left to `Value`, so its own
/// error messages stay.
impl<'de> Deserialize<'de> for DefaultValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Reader;

        impl<'de> Visitor<'de> for Reader {
            type Value = DefaultValue;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a value or a range")
            }

            fn visit_str<E: de::Error>(self, name: &str) -> Result<DefaultValue, E> {
                Value::deserialize(name.into_deserializer()).map(DefaultValue::Fixed)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<DefaultValue, A::Error> {
                let first = map.next_key::<String>()?;
                DefaultValue::read_map(first, map)
            }
        }

        deserializer.deserialize_any(Reader)
    }
}

/// A map whose first key has already been read.
struct Replay<A> {
    first: Option<String>,
    rest: A,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Replay<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        match self.first.take() {
            Some(key) => seed.deserialize(key.into_deserializer()).map(Some),
            None => self.rest.next_key_seed(seed),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.rest.next_value_seed(seed)
    }
}
