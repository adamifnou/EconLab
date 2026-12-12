//! A manifest as a plain JSON file: `"format": 1` first, then the manifest's fields.

use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{self, IgnoredAny, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::manifest::Manifest;

/// The only file format this engine reads.
const FORMAT: u64 = 1;

/// Why manifest text could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ManifestFileError {
    /// Not JSON. The position is 1-based.
    NotJson {
        line: usize,
        column: usize,
        reason: String,
    },
    /// No `format` field, or one that is not a whole number.
    NoFormat,
    /// A format this engine does not read.
    UnsupportedFormat { found: u64, reads: u64 },
    /// Valid JSON that is not a manifest: the reason names the field and the position.
    WrongShape(String),
}

impl fmt::Display for ManifestFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson {
                line,
                column,
                reason,
            } => write!(
                f,
                "this is not JSON: {reason} (line {line}, column {column})"
            ),
            Self::NoFormat => write!(f, "the file has no \"format\" field with a whole number"),
            Self::UnsupportedFormat { found, reads } => write!(
                f,
                "manifest format {found} is not supported: this engine reads format {reads}"
            ),
            Self::WrongShape(reason) => write!(f, "this is not a manifest: {reason}"),
        }
    }
}

impl std::error::Error for ManifestFileError {}

#[derive(Serialize)]
struct File<'a> {
    format: u64,
    #[serde(flatten)]
    manifest: &'a Manifest,
}

/// Only the format, read first. Everything else is skipped, so a repeated `format` still fails.
struct Probe {
    format: Option<serde_json::Value>,
}

impl<'de> Deserialize<'de> for Probe {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Reads;

        impl<'de> Visitor<'de> for Reads {
            type Value = Probe;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Probe, A::Error> {
                let mut format = None;
                while let Some(key) = map.next_key::<String>()? {
                    if key != "format" {
                        map.next_value::<IgnoredAny>()?;
                    } else if format.replace(map.next_value()?).is_some() {
                        return Err(de::Error::duplicate_field("format"));
                    }
                }
                Ok(Probe { format })
            }
        }

        deserializer.deserialize_map(Reads)
    }
}

/// The manifest's own fields, ignoring `format`, which `Probe` already checked.
struct Body(Manifest);

impl<'de> Deserialize<'de> for Body {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Skip<A>(A);

        impl<'de, A: MapAccess<'de>> MapAccess<'de> for Skip<A> {
            type Error = A::Error;

            fn next_key_seed<K: de::DeserializeSeed<'de>>(
                &mut self,
                seed: K,
            ) -> Result<Option<K::Value>, A::Error> {
                while let Some(key) = self.0.next_key::<String>()? {
                    if key == "format" {
                        self.0.next_value::<IgnoredAny>()?;
                    } else {
                        return seed.deserialize(key.into_deserializer()).map(Some);
                    }
                }
                Ok(None)
            }

            fn next_value_seed<V: de::DeserializeSeed<'de>>(
                &mut self,
                seed: V,
            ) -> Result<V::Value, A::Error> {
                self.0.next_value_seed(seed)
            }
        }

        struct Reads;

        impl<'de> Visitor<'de> for Reads {
            type Value = Body;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "a manifest object")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Body, A::Error> {
                Manifest::deserialize(MapAccessDeserializer::new(Skip(map))).map(Body)
            }
        }

        deserializer.deserialize_map(Reads)
    }
}

fn not_json(error: &serde_json::Error) -> ManifestFileError {
    ManifestFileError::NotJson {
        line: error.line(),
        column: error.column(),
        // The position is kept in its own fields, not repeated in the reason.
        reason: {
            let text = error.to_string();
            text.rsplit_once(" at line ")
                .map_or(text.clone(), |(r, _)| r.to_string())
        },
    }
}

/// Serde's type errors give a position but no field name: name the nearest key before it.
// shortcut: a `":` inside a string value could fool this; only the message suffers.
fn classify(text: &str, error: &serde_json::Error) -> ManifestFileError {
    if !error.is_data() {
        return not_json(error);
    }
    let message = error.to_string();
    if !message.starts_with("invalid") {
        return ManifestFileError::WrongShape(message);
    }
    let before: String = text
        .lines()
        .take(error.line())
        .enumerate()
        .map(|(i, l)| {
            if i + 1 == error.line() {
                l.chars().take(error.column()).collect()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let field = before.rfind("\":").and_then(|end| {
        before[..end]
            .rfind('"')
            .map(|start| &before[start + 1..end])
    });
    ManifestFileError::WrongShape(match field {
        Some(field) => format!("field `{field}`: {message}"),
        None => message,
    })
}

impl Manifest {
    /// Indented JSON: `"format": 1`, then the fields in their declared order. The format number
    /// lives only in the text, so a checkpoint's embedded manifest is unchanged.
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(&File {
            format: FORMAT,
            manifest: self,
        })
        .expect("plain data with string keys always serializes")
    }

    /// Reads the text back. Checks the format and the shape, not the meaning: that is
    /// `Model::start`'s job.
    pub fn from_text(text: &str) -> Result<Manifest, ManifestFileError> {
        let probe: Probe = serde_json::from_str(text).map_err(|error| classify(text, &error))?;
        let found = probe
            .format
            .and_then(|format| format.as_u64())
            .ok_or(ManifestFileError::NoFormat)?;
        if found != FORMAT {
            return Err(ManifestFileError::UnsupportedFormat {
                found,
                reads: FORMAT,
            });
        }
        serde_json::from_str::<Body>(text)
            .map(|body| body.0)
            .map_err(|error| classify(text, &error))
    }
}
