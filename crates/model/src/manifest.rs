//! The plain data that describes a whole simulation.

pub use econlab_kernel::Between;
use econlab_kernel::{Calendar, DefaultValue, EntityType, Resource, Value};
use std::fmt;

use serde::de::{self, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// Everything needed to start a simulation: which modules run, with which settings, on what
/// starting world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    /// What the model is for, shown in its description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// Of this model.
    pub version: u32,
    /// Must equal `econlab_kernel::engine_version()`.
    pub engine: String,
    /// In the order they install and, within a phase, run.
    pub modules: Vec<ModuleUse>,
    /// Categories this model deliberately leaves out.
    pub absent: Vec<Category>,
    pub entity_types: Vec<EntityType>,
    pub resources: Vec<Resource>,
    pub initial: Vec<EntityGroup>,
    pub calendar: Calendar,
    pub phases: Vec<String>,
    pub seed: u64,
    /// Declarative rules, run in the phase each names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<crate::Rule>,
}

/// A catalogue module chosen by a manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleUse {
    pub id: String,
    /// The exact version wanted.
    pub version: u32,
    pub parameters: Vec<(String, Value)>,
}

/// Identical initial entities of one type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityGroup {
    pub entity_type: String,
    /// 0 creates nothing, but the group must still be valid.
    pub count: u32,
    pub values: Vec<(String, GroupValue)>,
    /// Resource and the amount each entity holds. Non-storable stock expires as tick 0 closes.
    pub stocks: Vec<(String, i64)>,
}

/// What a starting property is set to: one value for every entity, or a spread over them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(into = "Wire")]
pub enum GroupValue {
    Plain(Value),
    Spread(Spread),
    Between(Between),
}

/// Member `i` of the group refers to entity `first + (i mod over)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spread {
    /// The type of the entities referred to.
    pub entity_type: String,
    /// The entity number of the first one referred to.
    pub first: u64,
    /// How many entities the references cycle over.
    pub over: u64,
}

/// The file shape on writing: a plain value writes exactly as a `Value` does.
#[derive(Serialize)]
#[serde(untagged)]
enum Wire {
    Plain(Value),
    Spread {
        #[serde(rename = "Spread")]
        spread: Spread,
    },
    Between {
        #[serde(rename = "Between")]
        between: Between,
    },
}

impl From<GroupValue> for Wire {
    fn from(value: GroupValue) -> Self {
        match value {
            GroupValue::Plain(value) => Self::Plain(value),
            GroupValue::Spread(spread) => Self::Spread { spread },
            GroupValue::Between(between) => Self::Between { between },
        }
    }
}

/// Reading looks at the first key: `Spread` and `Between` are theirs, anything else is left to `Value`, so
/// its own error messages stay.
impl<'de> Deserialize<'de> for GroupValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Reader;

        impl<'de> Visitor<'de> for Reader {
            type Value = GroupValue;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a value, a spread or a range")
            }

            fn visit_str<E: de::Error>(self, name: &str) -> Result<GroupValue, E> {
                Value::deserialize(name.into_deserializer()).map(GroupValue::Plain)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<GroupValue, A::Error> {
                let first = map.next_key::<String>()?;
                if first.as_deref() == Some("Spread") {
                    let spread = map.next_value()?;
                    return match map.next_key::<String>()? {
                        None => Ok(GroupValue::Spread(spread)),
                        Some(extra) => {
                            Err(de::Error::custom(format_args!("unknown field `{extra}`")))
                        }
                    };
                }
                Ok(match DefaultValue::read_map(first, map)? {
                    DefaultValue::Fixed(value) => GroupValue::Plain(value),
                    DefaultValue::Between { low, high } => {
                        GroupValue::Between(Between { low, high })
                    }
                })
            }
        }

        deserializer.deserialize_any(Reader)
    }
}

impl From<Value> for GroupValue {
    fn from(value: Value) -> Self {
        Self::Plain(value)
    }
}

/// A kind of economic mechanism a model must either use or declare absent (SRS 15.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Category {
    Behavior,
    Information,
    Demographics,
    Production,
    Allocation,
    Finance,
    Ownership,
    Institutions,
    ExternalSector,
}

impl Category {
    pub(crate) const ALL: [Category; 9] = [
        Category::Behavior,
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Allocation,
        Category::Finance,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ];
}
