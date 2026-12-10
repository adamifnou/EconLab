//! What a module declares, and what it sees while installing.

use econlab_kernel::{Value, ValueType, World};

use crate::manifest::Category;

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
}

impl Setup<'_> {
    pub fn world(&mut self) -> &mut World {
        self.world
    }
}
