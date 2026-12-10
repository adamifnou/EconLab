//! What a module declares, and what it sees while installing.

use econlab_kernel::{Process, Property, Random, Value, ValueType, World};

use crate::error::ManifestError;
use crate::manifest::{Category, ModuleUse};

/// One piece of economics. Its id must not contain `/`: the kernel sees its processes and
/// setup random streams as `<module id>/<name>`.
#[derive(Clone)]
pub struct Module {
    pub id: String,
    pub version: u32,
    /// Possibly none.
    pub categories: Vec<Category>,
    pub provides: Vec<Interface>,
    pub requires: Vec<Interface>,
    /// Module ids.
    pub conflicts: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub install: fn(&mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>>,
}

/// A label to match between modules: a name and a whole-number version.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    pub name: String,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub value_type: ValueType,
    /// `None`: the manifest must set it. `Some(Value::Null)`: it may be null.
    pub default: Option<Value>,
    pub unit: Option<String>,
}

/// What a module sees while installing.
pub struct Setup<'a> {
    pub(crate) world: &'a mut World,
    pub(crate) seed: u64,
    pub(crate) module: &'a str,
    /// Every declared parameter, in declared order.
    pub(crate) parameters: &'a [(String, Value)],
    pub(crate) processes: &'a mut Vec<Process>,
}

impl Module {
    /// The parameters `used` sets, with defaults filled in, in declared order.
    pub(crate) fn resolve(&self, used: &ModuleUse) -> Result<Vec<(String, Value)>, ManifestError> {
        let refuse = |parameter: &str, make: fn(String, String) -> ManifestError| {
            make(self.id.clone(), parameter.to_string())
        };
        let mut seen: Vec<&str> = vec![];
        for (name, _) in &used.parameters {
            if !self.parameters.iter().any(|p| p.name == *name) {
                return Err(refuse(name, |module, parameter| {
                    ManifestError::UnknownParameter { module, parameter }
                }));
            }
            if seen.contains(&name.as_str()) {
                return Err(refuse(name, |module, parameter| {
                    ManifestError::DuplicateParameter { module, parameter }
                }));
            }
            seen.push(name);
        }
        let mut resolved = vec![];
        for declared in &self.parameters {
            let given = used
                .parameters
                .iter()
                .find(|(name, _)| *name == declared.name);
            let value = match (given, &declared.default) {
                (Some((_, value)), _) | (None, Some(value)) => value.clone(),
                (None, None) => {
                    return Err(refuse(&declared.name, |module, parameter| {
                        ManifestError::MissingParameter { module, parameter }
                    }));
                }
            };
            let property = Property {
                name: declared.name.clone(),
                value_type: declared.value_type.clone(),
                optional: declared.default == Some(Value::Null),
                default: Value::Null,
                unit: declared.unit.clone(),
                mutable: true,
            };
            property
                .check_value(&value)
                .map_err(|reason| ManifestError::InvalidParameter {
                    module: self.id.clone(),
                    parameter: declared.name.clone(),
                    reason,
                })?;
            resolved.push((declared.name.clone(), value));
        }
        Ok(resolved)
    }
}

impl Setup<'_> {
    pub fn parameter(&self, name: &str) -> Option<&Value> {
        self.parameters
            .iter()
            .find(|(declared, _)| declared == name)
            .map(|(_, value)| value)
    }

    pub fn world(&mut self) -> &mut World {
        self.world
    }
}

impl Setup<'_> {
    /// A random stream for setup, named `<module id>/<stream>` so modules cannot clash.
    pub fn random(&self, stream: &str) -> Random {
        Random::new(self.seed, &format!("{}/{stream}", self.module))
    }

    /// Adds a process, which the kernel sees as `<module id>/<process name>`.
    pub fn add_process(&mut self, mut process: Process) {
        process.name = format!("{}/{}", self.module, process.name);
        self.processes.push(process);
    }
}
