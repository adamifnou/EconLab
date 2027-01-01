//! What a module declares, and what it sees while installing.

use econlab_kernel::{
    Calendar, Invariant, Process, Property, Random, RegistrationError, Value, ValueType, World,
};

use serde::Serialize;

use crate::error::ManifestError;
use crate::manifest::{Category, ModuleUse};

/// One piece of economics. Its id must not contain `/`: the kernel sees its processes,
/// invariants and setup random streams as `<module id>/<name>`.
#[derive(Clone, Serialize)]
pub struct Module {
    /// Unique within a catalogue.
    pub id: String,
    pub version: u32,
    /// Possibly none.
    pub categories: Vec<Category>,
    pub provides: Vec<Interface>,
    pub requires: Vec<Interface>,
    /// Module ids.
    pub conflicts: Vec<String>,
    /// Names are unique within a module.
    pub parameters: Vec<Parameter>,
    /// What the module says about itself (SRS 7.2). Left out of the catalogue JSON while empty.
    #[serde(skip_serializing_if = "Description::is_empty")]
    pub description: Description,
    /// Only a repeatable module may be listed more than once in a manifest. Left out of the catalogue JSON while false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repeatable: bool,
    /// Must check that any entity type, resource or property its parameters name exists.
    #[serde(skip)]
    pub install: fn(&mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>>,
}

/// The design concepts of ODD+D (Müller et al. 2013) a module may supply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Concept {
    Background,
    DecisionMaking,
    Learning,
    Sensing,
    Prediction,
    Interaction,
    Collectives,
    Heterogeneity,
    Stochasticity,
    Observation,
}

impl Concept {
    pub(crate) const ALL: [Concept; 10] = [
        Concept::Background,
        Concept::DecisionMaking,
        Concept::Learning,
        Concept::Sensing,
        Concept::Prediction,
        Concept::Interaction,
        Concept::Collectives,
        Concept::Heterogeneity,
        Concept::Stochasticity,
        Concept::Observation,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Concept::Background => "Background",
            Concept::DecisionMaking => "Decision-making",
            Concept::Learning => "Learning",
            Concept::Sensing => "Sensing",
            Concept::Prediction => "Prediction",
            Concept::Interaction => "Interaction",
            Concept::Collectives => "Collectives",
            Concept::Heterogeneity => "Heterogeneity",
            Concept::Stochasticity => "Stochasticity",
            Concept::Observation => "Observation",
        }
    }
}

/// What a module says about itself, in plain sentences (SRS 7.2).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Description {
    pub inputs: String,
    pub outputs: String,
    pub constraints: String,
    pub information: String,
    /// The random streams it draws from, or that it uses none.
    pub randomness: String,
    /// The ODD+D design concepts this module supplies, each with how.
    pub concepts: Vec<(Concept, String)>,
    /// What it does on bad input or an impossible transaction.
    pub failure: String,
    /// One paragraph stating the economic rule.
    pub rule: String,
    /// The literature the rule follows, or that it is EconLab's own design.
    pub source: String,
}

impl Description {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A label to match between modules: a name and a whole-number version.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Interface {
    pub name: String,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Parameter {
    pub name: String,
    pub value_type: ValueType,
    /// `None`: the manifest must set it. `Some(Value::Null)`: it may be null.
    pub default: Option<Value>,
    pub unit: Option<String>,
    /// A whole-number parameter that may also be a property name each agent reads its setting from.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub per_agent: bool,
}

/// What a module sees while installing.
pub struct Setup<'a> {
    pub(crate) world: &'a mut World,
    pub(crate) seed: u64,
    pub(crate) module: &'a str,
    pub(crate) calendar: &'a Calendar,
    pub(crate) phases: &'a [String],
    /// The module's declared parameters.
    pub(crate) declared: &'a [Parameter],
    /// Every declared parameter's value, in declared order.
    pub(crate) parameters: &'a [(String, Value)],
    /// Every module the manifest lists, for checks across modules.
    pub(crate) modules: &'a [ModuleUse],
    pub(crate) processes: &'a mut Vec<Process>,
    /// (entity type, property) pairs no rule may change.
    pub(crate) guarded: &'a mut Vec<(String, String)>,
    /// The event kinds modules declare they commit.
    pub(crate) event_kinds: &'a mut Vec<String>,
}

/// The catalogue as JSON, in the vocabulary manifest files use.
pub fn describe_catalogue(modules: &[Module]) -> String {
    serde_json::to_string(modules).expect("plain data with string keys always serializes")
}

impl Module {
    /// The first required interface that no earlier module provides.
    pub(crate) fn check_requires(&self, provided: &[Interface]) -> Result<(), ManifestError> {
        match self
            .requires
            .iter()
            .find(|wanted| !provided.contains(wanted))
        {
            Some(interface) => Err(ManifestError::MissingInterface {
                module: self.id.clone(),
                interface: interface.clone(),
            }),
            None => Ok(()),
        }
    }

    /// The parameters `used` sets, with defaults filled in, in declared order.
    pub(crate) fn resolve(&self, used: &ModuleUse) -> Result<Vec<(String, Value)>, ManifestError> {
        let module = || self.id.clone();
        let mut seen: Vec<&str> = vec![];
        for (name, _) in &used.parameters {
            if !self.parameters.iter().any(|p| p.name == *name) {
                return Err(ManifestError::UnknownParameter {
                    module: module(),
                    parameter: name.clone(),
                });
            }
            if seen.contains(&name.as_str()) {
                return Err(ManifestError::DuplicateParameter {
                    module: module(),
                    parameter: name.clone(),
                });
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
                    return Err(ManifestError::MissingParameter {
                        module: module(),
                        parameter: declared.name.clone(),
                    });
                }
            };
            let property = Property {
                name: declared.name.clone(),
                value_type: declared.value_type.clone(),
                optional: declared.default == Some(Value::Null),
                default: Value::Null.into(),
                unit: declared.unit.clone(),
                mutable: true,
            };
            // The property name is checked when the module installs.
            if !(declared.per_agent && matches!(value, Value::String(_))) {
                property
                    .check_value(&value)
                    .map_err(|reason| ManifestError::InvalidParameter {
                        module: module(),
                        parameter: declared.name.clone(),
                        reason,
                    })?;
            }
            resolved.push((declared.name.clone(), value));
        }
        Ok(resolved)
    }
}

impl Setup<'_> {
    /// The declaration of a parameter; `None` if undeclared.
    pub fn declared(&self, name: &str) -> Option<&Parameter> {
        self.declared.iter().find(|p| p.name == name)
    }

    /// The value of a declared parameter, defaults filled in; `None` if undeclared.
    pub fn parameter(&self, name: &str) -> Option<&Value> {
        self.parameters
            .iter()
            .find(|(declared, _)| declared == name)
            .map(|(_, value)| value)
    }

    /// What the manifest says of the module `id`; `None` if it does not list it.
    pub fn module_use(&self, id: &str) -> Option<&ModuleUse> {
        self.modules.iter().find(|used| used.id == id)
    }

    /// The length in ticks of the calendar's unit or of one of its periods; `None` for any other name.
    pub fn ticks(&self, name: &str) -> Option<u64> {
        let calendar = self.calendar;
        if calendar.unit == name {
            return Some(1);
        }
        let period = calendar.periods.iter().find(|p| p.name == name);
        period.map(|p| p.ticks)
    }

    /// The model's phases, in the order they run.
    pub fn phases(&self) -> &[String] {
        self.phases
    }

    /// The world, for changes at tick 0.
    pub fn world(&mut self) -> &mut World {
        self.world
    }

    /// A random stream for setup, named `<module id>/<stream>` so modules cannot clash.
    pub fn random(&self, stream: &str) -> Random {
        Random::new(self.seed, &format!("{}/{stream}", self.module))
    }

    /// Reserves a property: declarative rules may read it but a manifest that has one change it
    /// is refused at start.
    pub fn guard(&mut self, entity_type: &str, property: &str) {
        self.guarded
            .push((entity_type.to_string(), property.to_string()));
    }

    /// Declares event kinds this module's processes commit, so that `Model::event_kinds` lists them.
    pub fn declare_events(&mut self, kinds: &[&str]) {
        self.event_kinds.extend(kinds.iter().map(|k| k.to_string()));
    }

    /// Adds a process, which the kernel sees as `<module id>/<process name>`.
    pub fn add_process(&mut self, mut process: Process) {
        process.name = self.qualify(process.name);
        self.processes.push(process);
    }

    /// Adds an invariant, which the kernel sees as `<module id>/<invariant name>`.
    pub fn add_invariant(&mut self, mut invariant: Invariant) -> Result<(), RegistrationError> {
        invariant.name = self.qualify(invariant.name);
        self.world.add_invariant(invariant)
    }

    /// An empty name stays empty so that the kernel refuses it, as it would any name.
    fn qualify(&self, name: String) -> String {
        if name.is_empty() {
            name
        } else {
            format!("{}/{name}", self.module)
        }
    }
}
