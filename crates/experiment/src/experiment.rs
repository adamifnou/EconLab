//! The experiment file: scenarios, sweeps, seeds and metrics over one manifest.

use econlab_kernel::{EntityType, Value, ValueType};
use econlab_model::{
    EntityGroup, GroupValue, Manifest, ManifestError, ManifestFileError, Model, Module, Rule,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

/// The statistics a distribution metric records, in output order.
pub(crate) const STATISTICS: [&str; 10] = [
    "min", "p10", "p25", "median", "p75", "p90", "max", "mean", "sd", "gini",
];

/// Why an experiment could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ExperimentError {
    /// The experiment text is not JSON of the expected shape.
    Unreadable(String),
    Manifest(ManifestFileError),
    NoSeeds,
    RepeatedSeed(u64),
    ZeroDays,
    ZeroEvery,
    /// The last tick would not be sampled.
    DaysNotMultiple {
        days: u64,
        every: u64,
    },
    RepeatedScenario(String),
    UnknownBaseline(String),
    UnknownScenario(String),
    /// An override names a module the manifest does not use.
    ModuleNotUsed {
        scenario: String,
        module: String,
    },
    /// An override names a module the manifest lists more than once.
    ModuleListedTwice {
        scenario: String,
        module: String,
    },
    /// A rule override names no rule, a field other than `active`, `priority`,
    /// `when.value` or `then.value`, or a value of the wrong type.
    BadRuleOverride {
        scenario: String,
        rule: String,
        reason: String,
    },
    /// A group override names a group the manifest does not have.
    NoSuchGroup {
        scenario: String,
        group: usize,
    },
    /// A group override names a type other than the group's own.
    WrongGroupType {
        scenario: String,
        group: usize,
        given: String,
        actual: String,
    },
    /// The scenario's manifest does not start (unknown parameter, refused value, ...).
    Refused {
        scenario: String,
        reason: ManifestError,
    },
    /// A metric must set exactly one of `count`, `distribution`, `values`, `increases`, `stock`, `total` and `flow`.
    BadMetric(String),
    RepeatedMetric(String),
    /// A metric's own `every` is zero or not a multiple of the experiment's.
    BadMetricEvery(String),
    /// Only `values` metrics take `ids`.
    IdsNotAllowed(String),
    /// Two metrics would write rows under the same name.
    RepeatedRow(String),
    /// A distribution needs a value on every entity, which an optional property does not give.
    OptionalProperty {
        entity_type: String,
        property: String,
    },
    UnknownEntityType(String),
    UnknownResource(String),
    /// Only count, distribution, values, increases and total metrics take a `where`.
    WhereNotAllowed(String),
    /// A `where` sets exactly one of the bounds, `null` or `differs_from`, and `at_least` may not exceed `at_most`.
    BadWhere(String),
    /// A flow sets the wrong mix of resource, property and entity type.
    BadFlow {
        metric: String,
        reason: &'static str,
    },
    /// A flow names an event kind that no scenario's model records.
    UnknownEvent {
        metric: String,
        event: String,
        known: Vec<String>,
    },
    /// An `events` list entry names an event kind that no scenario's model records.
    UnknownEventsEntry {
        event: String,
        known: Vec<String>,
    },
    UnknownProperty {
        entity_type: String,
        property: String,
    },
    NotWholeNumber {
        entity_type: String,
        property: String,
    },
}

impl fmt::Display for ExperimentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(reason) => write!(f, "the experiment cannot be read: {reason}"),
            Self::Manifest(error) => write!(f, "the manifest cannot be read: {error}"),
            Self::NoSeeds => write!(f, "the experiment lists no seeds"),
            Self::RepeatedSeed(seed) => write!(f, "seed {seed} is listed twice"),
            Self::ZeroDays => write!(f, "days must be at least 1"),
            Self::ZeroEvery => write!(f, "every must be at least 1"),
            Self::DaysNotMultiple { days, every } => {
                write!(f, "days ({days}) must be a multiple of every ({every})")
            }
            Self::RepeatedScenario(name) => write!(f, "scenario name `{name}` is used twice"),
            Self::UnknownBaseline(name) => write!(f, "baseline `{name}` is not a scenario"),
            Self::UnknownScenario(name) => write!(f, "there is no scenario `{name}`"),
            Self::ModuleNotUsed { scenario, module } => {
                write!(
                    f,
                    "scenario `{scenario}` overrides module `{module}`, which the manifest does not use"
                )
            }
            Self::ModuleListedTwice { scenario, module } => {
                write!(
                    f,
                    "scenario `{scenario}` overrides module `{module}`, which the manifest lists more than once, so the override cannot tell which entry is meant"
                )
            }
            Self::BadRuleOverride {
                scenario,
                rule,
                reason,
            } => write!(f, "scenario `{scenario}` overrides rule `{rule}`: {reason}"),
            Self::NoSuchGroup { scenario, group } => {
                write!(
                    f,
                    "scenario `{scenario}` overrides group {group}, which the manifest does not have"
                )
            }
            Self::WrongGroupType {
                scenario,
                group,
                given,
                actual,
            } => write!(
                f,
                "scenario `{scenario}` overrides group {group} as `{given}`, but that group is `{actual}`"
            ),
            Self::Refused { scenario, reason } => {
                write!(f, "scenario `{scenario}` is refused: {reason}")
            }
            Self::RepeatedMetric(name) => write!(f, "metric name `{name}` is used twice"),
            Self::RepeatedRow(name) => write!(f, "two metrics both record rows named `{name}`"),
            Self::OptionalProperty {
                entity_type,
                property,
            } => write!(
                f,
                "property `{property}` of `{entity_type}` is optional, so a distribution over it is undefined"
            ),
            Self::BadMetricEvery(name) => write!(
                f,
                "metric `{name}` has an every that is zero or not a multiple of the experiment's every"
            ),
            Self::IdsNotAllowed(name) => {
                write!(f, "metric `{name}` cannot set ids: only values takes it")
            }
            Self::BadMetric(name) => {
                write!(
                    f,
                    "metric `{name}` must set exactly one of count, distribution, values, increases, stock, total and flow"
                )
            }
            Self::BadFlow { metric, reason } => write!(f, "flow metric `{metric}`: {reason}"),
            Self::BadWhere(name) => write!(
                f,
                "metric `{name}` has a where that does not set exactly one of bounds, null and differs_from, or at_least above at_most"
            ),
            Self::WhereNotAllowed(name) => {
                write!(
                    f,
                    "metric `{name}` cannot have a where: only count, distribution, values, increases and total take one"
                )
            }
            Self::UnknownResource(name) => {
                write!(f, "resource `{name}` is not in the manifest")
            }
            Self::UnknownEntityType(name) => {
                write!(f, "entity type `{name}` is not in the manifest")
            }
            Self::UnknownEvent {
                metric,
                event,
                known,
            } => write!(
                f,
                "flow metric `{metric}` names event kind `{event}`, which the model never records; known kinds: {}",
                known.join(", ")
            ),
            Self::UnknownEventsEntry { event, known } => write!(
                f,
                "events entry `{event}` is an event kind the model never records; known kinds: {}",
                known.join(", ")
            ),
            Self::UnknownProperty {
                entity_type,
                property,
            } => {
                write!(
                    f,
                    "entity type `{entity_type}` has no property `{property}`"
                )
            }
            Self::NotWholeNumber {
                entity_type,
                property,
            } => {
                write!(
                    f,
                    "property `{property}` of `{entity_type}` is not a whole number"
                )
            }
        }
    }
}

impl std::error::Error for ExperimentError {}

fn group<'a>(
    manifest: &'a mut Manifest,
    scenario: &str,
    index: usize,
    entity_type: &str,
) -> Result<&'a mut EntityGroup, ExperimentError> {
    let group = manifest
        .initial
        .get_mut(index)
        .ok_or_else(|| ExperimentError::NoSuchGroup {
            scenario: scenario.to_string(),
            group: index,
        })?;
    if group.entity_type != entity_type {
        return Err(ExperimentError::WrongGroupType {
            scenario: scenario.to_string(),
            group: index,
            given: entity_type.to_string(),
            actual: group.entity_type.clone(),
        });
    }
    Ok(group)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleOverride {
    pub module: String,
    pub parameter: String,
    pub value: Value,
}

/// Appends a rule, written as in manifest files, after the manifest's rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddRule {
    pub add_rule: Rule,
}

/// Sets the count of `initial[group]`; `entity_type` must name that group's type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupCount {
    pub group: usize,
    pub entity_type: String,
    pub count: u32,
}

/// Sets or adds the starting value of one property of `initial[group]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupProperty {
    pub group: usize,
    pub entity_type: String,
    pub property: String,
    pub value: GroupValue,
}

/// Sets or adds the starting stock of one resource in `initial[group]`.
/// The amount must be positive: 0 does not remove a stock, the model refuses it at start (`Refused`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupStock {
    pub group: usize,
    pub entity_type: String,
    pub resource: String,
    pub amount: i64,
}

/// Sets one field of the rule with this id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleOverride {
    pub rule: String,
    pub field: String,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Override {
    Module(ModuleOverride),
    Rule(RuleOverride),
    AddRule(AddRule),
    GroupCount(GroupCount),
    GroupProperty(GroupProperty),
    GroupStock(GroupStock),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    pub overrides: Vec<Override>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sweep {
    pub name: String,
    pub module: String,
    pub parameter: String,
    pub values: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistributionSpec {
    pub entity_type: String,
    pub property: String,
}

/// Keeps entities by one test on a property: within the inclusive bounds
/// (`at_least`, `at_most`, whole numbers), null (`null: true`) or not null (`null: false`),
/// or different from another property (`differs_from`). Exactly one kind of test is set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Where {
    pub property: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_most: Option<i64>,
    /// `true` keeps entities whose property is null, `false` those whose property is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null: Option<bool>,
    /// Keeps entities whose property differs from this other property on the same entity.
    /// Any value type, but both properties must have the same one. Two nulls are equal; a null
    /// against a set value counts as different (e.g. an entity created after the copy was taken).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub differs_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockSpec {
    pub entity_type: String,
    pub resource: String,
}

/// What a total reports: the sum at the row's tick, or the daily sums added up over the window.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Over {
    End,
    Sum,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TotalSpec {
    pub entity_type: String,
    pub property: String,
    pub over: Over,
}

/// Which kind of resource change a flow adds up.
///
/// Identity: for living entities of type T and resource R over a window, closing stock =
/// opening + added + transferred + made - removed - expired - sent - used (each filtered by T and
/// R). A transfer within T appears in both `transferred` and `sent` and nets out. It is exact
/// because an entity cannot end while holding stock, its type never changes, and expiry is
/// recorded in the tick it closes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FlowChange {
    Added,
    /// Every removal, not only consumption.
    Removed,
    Expired,
    /// Gross volume moved, counted by the receiver's type.
    Transferred,
    /// The amounts of transfers of the resource, counted by the sender's type; without
    /// `entity_type` it equals `transferred` without one, i.e. gross volume.
    Sent,
    /// Transformation outputs only (inputs are not counted), by the transforming entity's type.
    Made,
    /// The amount of the resource among Transformed inputs, by the transforming entity's type;
    /// mirrors `made`.
    Used,
    /// The sum of positive per-write changes of a whole-number property, so it is gross if a
    /// mechanism writes twice in one event, and starting values at creation are not counted.
    /// For a level property it measures rises in the level, not a flow.
    Increase,
    /// Counts events; names no resource, property or entity type.
    Events,
}

/// The amounts of one change kind over the window, narrowed by event kind and holder type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowSpec {
    pub change: FlowChange,
    /// Every change kind but `increase` names a resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// Only `increase` names a property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
}

impl FlowSpec {
    /// The resource or property the flow follows; validation guarantees exactly one.
    pub(crate) fn target(&self) -> &str {
        self.resource
            .as_ref()
            .or(self.property.as_ref())
            .expect("validated flow")
    }
}

/// The one kind a metric sets.
pub(crate) enum Kind<'a> {
    Count(&'a str),
    Distribution(&'a DistributionSpec),
    Values(&'a DistributionSpec),
    Increases(&'a DistributionSpec),
    Stock(&'a StockSpec),
    Total(&'a TotalSpec),
    Flow(&'a FlowSpec),
}

/// Exactly one of `count`, `distribution`, `values`, `increases`, `stock`, `total` and `flow` is set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    /// The name the metric's row is reported under; the key for `distribution` is `<name>.<stat>`.
    pub name: String,
    /// Reports the number of kept living entities of this type at the row's tick. Takes a `where`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// Reports ten statistics, `<name>.<stat>`, of kept entities' whole-number values at the row's tick. Takes a `where`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distribution: Option<DistributionSpec>,
    /// Reports a JSON array of each kept entity's whole-number value of the property, in entity
    /// order. Takes a `where`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<DistributionSpec>,
    /// On a `values` metric, adds `ids` to the row: the kept entity ids, parallel to `value`.
    /// Only `values` takes it: an `increases` row always carries its ids.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ids: bool,
    /// Reports a JSON array, with `ids`, of each kept entity's summed positive writes of the
    /// whole-number property since the previous row, in entity order. Takes a `where`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub increases: Option<DistributionSpec>,
    /// Reports the summed stock of the resource across all living entities of the type at the row's tick. Takes no `where`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock: Option<StockSpec>,
    /// Reports the summed whole-number property of kept entities. With `over: end` it is read at the row's tick;
    /// with `over: sum` it adds each day's sum over the window since the previous row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<TotalSpec>,
    /// Reports the summed amounts of one change kind over the window since the previous row. Takes no `where`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<FlowSpec>,
    /// Rows for this metric only every this many days (a multiple of the experiment's `every`); its window spans them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<u64>,
    /// Keeps only the entities that pass one test; applies to the kinds that take a `where`.
    #[serde(default, rename = "where", skip_serializing_if = "Option::is_none")]
    pub filter: Option<Where>,
}

impl Metric {
    /// `None` unless exactly one kind is set.
    pub(crate) fn kind(&self) -> Option<Kind<'_>> {
        let mut kinds = [
            self.count.as_deref().map(Kind::Count),
            self.distribution.as_ref().map(Kind::Distribution),
            self.values.as_ref().map(Kind::Values),
            self.increases.as_ref().map(Kind::Increases),
            self.stock.as_ref().map(Kind::Stock),
            self.total.as_ref().map(Kind::Total),
            self.flow.as_ref().map(Kind::Flow),
        ]
        .into_iter()
        .flatten();
        match (kinds.next(), kinds.next()) {
            (Some(kind), None) => Some(kind),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    /// Read by the command-line tool; the library takes the manifest text.
    #[allow(dead_code)]
    manifest: String,
    days: u64,
    #[serde(default = "one")]
    every: u64,
    seeds: Vec<u64>,
    baseline: String,
    scenarios: Vec<Scenario>,
    sweeps: Vec<Sweep>,
    metrics: Vec<Metric>,
    #[serde(default)]
    events: Vec<String>,
}

fn one() -> u64 {
    1
}

/// The manifest path the experiment file names, relative to that file.
pub fn manifest_path(experiment: &str) -> Result<String, ExperimentError> {
    let file: serde_json::Value = serde_json::from_str(experiment)
        .map_err(|error| ExperimentError::Unreadable(error.to_string()))?;
    match &file["manifest"] {
        serde_json::Value::String(path) => Ok(path.clone()),
        _ => Err(ExperimentError::Unreadable(
            "`manifest` must be a path".to_string(),
        )),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Experiment {
    pub manifest: Manifest,
    pub days: u64,
    /// Rows are written at ticks that are multiples of this.
    pub every: u64,
    pub baseline: String,
    pub metrics: Vec<Metric>,
    /// Event kinds whose records go into the output.
    pub events: Vec<String>,
    seeds: Vec<u64>,
    /// Listed scenarios, then one per sweep value.
    scenarios: Vec<Scenario>,
}

impl Experiment {
    /// Parses, expands and refuses anything wrong before any run.
    pub fn from_text(
        experiment: &str,
        manifest: &str,
        catalogue: &[Module],
    ) -> Result<Experiment, ExperimentError> {
        let file: File = serde_json::from_str(experiment)
            .map_err(|error| ExperimentError::Unreadable(error.to_string()))?;
        let manifest = Manifest::from_text(manifest).map_err(ExperimentError::Manifest)?;
        let mut scenarios = file.scenarios;
        for sweep in &file.sweeps {
            for value in &sweep.values {
                scenarios.push(Scenario {
                    name: format!("{}={}", sweep.name, plain(value)),
                    overrides: vec![Override::Module(ModuleOverride {
                        module: sweep.module.clone(),
                        parameter: sweep.parameter.clone(),
                        value: value.clone(),
                    })],
                });
            }
        }
        let experiment = Experiment {
            manifest,
            days: file.days,
            every: file.every,
            baseline: file.baseline,
            metrics: file.metrics,
            events: file.events,
            seeds: file.seeds,
            scenarios,
        };
        experiment.validate(catalogue)?;
        Ok(experiment)
    }

    fn validate(&self, catalogue: &[Module]) -> Result<(), ExperimentError> {
        if self.days == 0 {
            return Err(ExperimentError::ZeroDays);
        }
        if self.every == 0 {
            return Err(ExperimentError::ZeroEvery);
        }
        if !self.days.is_multiple_of(self.every) {
            return Err(ExperimentError::DaysNotMultiple {
                days: self.days,
                every: self.every,
            });
        }
        let Some(first_seed) = self.seeds.first() else {
            return Err(ExperimentError::NoSeeds);
        };
        for (i, seed) in self.seeds.iter().enumerate() {
            if self.seeds[..i].contains(seed) {
                return Err(ExperimentError::RepeatedSeed(*seed));
            }
        }
        let names = self.scenarios();
        for (i, name) in names.iter().enumerate() {
            if names[..i].contains(name) {
                return Err(ExperimentError::RepeatedScenario((*name).to_string()));
            }
        }
        if !names.contains(&self.baseline.as_str()) {
            return Err(ExperimentError::UnknownBaseline(self.baseline.clone()));
        }
        let mut rows: Vec<String> = vec![];
        for (i, metric) in self.metrics.iter().enumerate() {
            if self.metrics[..i].iter().any(|m| m.name == metric.name) {
                return Err(ExperimentError::RepeatedMetric(metric.name.clone()));
            }
            self.check_metric(metric)?;
            let names = match metric.kind() {
                Some(Kind::Distribution(_)) => {
                    STATISTICS.map(|s| format!("{}.{s}", metric.name)).to_vec()
                }
                _ => vec![metric.name.clone()],
            };
            for name in names {
                if rows.contains(&name) {
                    return Err(ExperimentError::RepeatedRow(name));
                }
                rows.push(name);
            }
        }
        let mut known = BTreeSet::new();
        for name in names {
            let manifest = self.manifest_for(name, *first_seed)?;
            let model =
                Model::start(manifest, catalogue).map_err(|reason| ExperimentError::Refused {
                    scenario: name.to_string(),
                    reason,
                })?;
            known.extend(model.event_kinds());
        }
        if let Some(event) = self.events.iter().find(|e| !known.contains(*e)) {
            return Err(ExperimentError::UnknownEventsEntry {
                event: event.clone(),
                known: known.into_iter().collect(),
            });
        }
        for metric in &self.metrics {
            let Some(Kind::Flow(FlowSpec {
                event: Some(event), ..
            })) = metric.kind()
            else {
                continue;
            };
            if !known.contains(event) {
                return Err(ExperimentError::UnknownEvent {
                    metric: metric.name.clone(),
                    event: event.clone(),
                    known: known.into_iter().collect(),
                });
            }
        }
        Ok(())
    }

    fn check_metric(&self, metric: &Metric) -> Result<(), ExperimentError> {
        if metric
            .every
            .is_some_and(|n| n == 0 || !n.is_multiple_of(self.every))
        {
            return Err(ExperimentError::BadMetricEvery(metric.name.clone()));
        }
        if metric.ids && !matches!(metric.kind(), Some(Kind::Values(_))) {
            return Err(ExperimentError::IdsNotAllowed(metric.name.clone()));
        }
        if metric.filter.is_some() && matches!(metric.kind(), Some(Kind::Stock(_) | Kind::Flow(_)))
        {
            return Err(ExperimentError::WhereNotAllowed(metric.name.clone()));
        }
        let (entity_type, property) = match metric.kind() {
            Some(Kind::Count(entity_type)) => (entity_type, None),
            Some(Kind::Distribution(spec) | Kind::Values(spec) | Kind::Increases(spec)) => {
                (&spec.entity_type[..], Some(&spec.property))
            }
            Some(Kind::Stock(spec)) => {
                if !self
                    .manifest
                    .resources
                    .iter()
                    .any(|r| r.name == spec.resource)
                {
                    return Err(ExperimentError::UnknownResource(spec.resource.clone()));
                }
                (&spec.entity_type[..], None)
            }
            Some(Kind::Total(spec)) => (&spec.entity_type[..], Some(&spec.property)),
            Some(Kind::Flow(spec)) => return self.check_flow(&metric.name, spec),
            None => return Err(ExperimentError::BadMetric(metric.name.clone())),
        };
        let declared = self
            .manifest
            .entity_types
            .iter()
            .find(|t| t.name == *entity_type)
            .ok_or_else(|| ExperimentError::UnknownEntityType(entity_type.to_string()))?;
        if let Some(property) = property {
            self.check_property(declared, property)?;
        }
        let Some(filter) = &metric.filter else {
            return Ok(());
        };
        let bounded = filter.at_least.is_some() || filter.at_most.is_some();
        let tests = usize::from(bounded)
            + usize::from(filter.null.is_some())
            + usize::from(filter.differs_from.is_some());
        let inverted =
            matches!((filter.at_least, filter.at_most), (Some(low), Some(high)) if low > high);
        // A where with no test is refused after its property is checked, so an unknown property
        // is reported as such.
        if tests > 1 || inverted {
            return Err(ExperimentError::BadWhere(metric.name.clone()));
        }
        if bounded {
            return self.check_property(declared, &filter.property);
        }
        // Null and differs-from tests apply to any declared property, optional or not.
        let declared_type = |name: &String| {
            declared
                .properties
                .iter()
                .find(|p| p.name == *name)
                .map(|p| &p.value_type)
                .ok_or_else(|| ExperimentError::UnknownProperty {
                    entity_type: declared.name.clone(),
                    property: name.clone(),
                })
        };
        let kind = declared_type(&filter.property)?;
        let other = filter
            .differs_from
            .as_ref()
            .map(declared_type)
            .transpose()?;
        let mismatched =
            other.is_some_and(|o| std::mem::discriminant(kind) != std::mem::discriminant(o));
        if tests == 0 || mismatched {
            return Err(ExperimentError::BadWhere(metric.name.clone()));
        }
        Ok(())
    }

    fn check_flow(&self, metric: &str, spec: &FlowSpec) -> Result<(), ExperimentError> {
        let bad = |reason: &'static str| ExperimentError::BadFlow {
            metric: metric.to_string(),
            reason,
        };
        if spec.change == FlowChange::Events {
            return match (&spec.resource, &spec.property, &spec.entity_type) {
                (None, None, None) => Ok(()),
                _ => Err(bad("events take no resource, property or entity_type")),
            };
        }
        let declared = match &spec.entity_type {
            Some(name) => Some(
                self.manifest
                    .entity_types
                    .iter()
                    .find(|t| t.name == *name)
                    .ok_or_else(|| ExperimentError::UnknownEntityType(name.clone()))?,
            ),
            None => None,
        };
        if spec.change == FlowChange::Increase {
            let (None, Some(property), Some(declared)) = (&spec.resource, &spec.property, declared)
            else {
                return Err(bad(
                    "an increase needs a property and an entity_type, and no resource",
                ));
            };
            return self.check_property(declared, property);
        }
        let (Some(resource), None) = (&spec.resource, &spec.property) else {
            return Err(bad("this change needs a resource and no property"));
        };
        if self.manifest.resources.iter().any(|r| r.name == *resource) {
            Ok(())
        } else {
            Err(ExperimentError::UnknownResource(resource.clone()))
        }
    }

    /// The property must be declared, whole-number and not optional.
    fn check_property(&self, declared: &EntityType, property: &str) -> Result<(), ExperimentError> {
        let entity_type = &declared.name;
        let found = declared.properties.iter().find(|p| p.name == property);
        if found.is_some_and(|p| p.optional) {
            return Err(ExperimentError::OptionalProperty {
                entity_type: entity_type.clone(),
                property: property.to_string(),
            });
        }
        match found.map(|p| &p.value_type) {
            None => Err(ExperimentError::UnknownProperty {
                entity_type: entity_type.clone(),
                property: property.to_string(),
            }),
            Some(ValueType::Integer { .. }) => Ok(()),
            Some(_) => Err(ExperimentError::NotWholeNumber {
                entity_type: entity_type.clone(),
                property: property.to_string(),
            }),
        }
    }

    /// The manifest one run of `scenario` starts from: the overrides applied and `seed` set.
    /// The runner passes it to `Model::start`.
    pub fn manifest_for(&self, scenario: &str, seed: u64) -> Result<Manifest, ExperimentError> {
        let mut manifest = self.manifest.clone();
        manifest.seed = seed;
        self.apply_overrides(scenario, manifest)
    }

    /// `manifest` with the scenario's overrides applied.
    pub fn apply_overrides(
        &self,
        scenario: &str,
        mut manifest: Manifest,
    ) -> Result<Manifest, ExperimentError> {
        let scenario = self
            .scenarios
            .iter()
            .find(|s| s.name == scenario)
            .ok_or_else(|| ExperimentError::UnknownScenario(scenario.to_string()))?;
        for over in &scenario.overrides {
            let over = match over {
                Override::Module(over) => over,
                Override::GroupCount(over) => {
                    group(&mut manifest, &scenario.name, over.group, &over.entity_type)?.count =
                        over.count;
                    continue;
                }
                Override::GroupProperty(over) => {
                    let values =
                        &mut group(&mut manifest, &scenario.name, over.group, &over.entity_type)?
                            .values;
                    match values.iter_mut().find(|(n, _)| *n == over.property) {
                        Some(slot) => slot.1 = over.value.clone(),
                        None => values.push((over.property.clone(), over.value.clone())),
                    }
                    continue;
                }
                Override::GroupStock(over) => {
                    let stocks =
                        &mut group(&mut manifest, &scenario.name, over.group, &over.entity_type)?
                            .stocks;
                    match stocks.iter_mut().find(|(n, _)| *n == over.resource) {
                        Some(slot) => slot.1 = over.amount,
                        None => stocks.push((over.resource.clone(), over.amount)),
                    }
                    continue;
                }
                Override::AddRule(add) => {
                    manifest.rules.push(add.add_rule.clone());
                    continue;
                }
                Override::Rule(over) => {
                    let bad = |reason: &str| ExperimentError::BadRuleOverride {
                        scenario: scenario.name.clone(),
                        rule: over.rule.clone(),
                        reason: format!("field `{}`: {reason}", over.field),
                    };
                    let rule = manifest
                        .rules
                        .iter_mut()
                        .find(|r| r.id == over.rule)
                        .ok_or_else(|| bad("there is no such rule"))?;
                    match (over.field.as_str(), &over.value) {
                        ("active", Value::Boolean(on)) => rule.active = *on,
                        ("active", _) => return Err(bad("`active` takes a Boolean")),
                        ("priority", Value::Integer(n)) => rule.priority = *n,
                        ("when.value", Value::Integer(n)) => rule.when.value = *n,
                        ("then.value", Value::Integer(n)) => rule.then.value = *n,
                        ("priority" | "when.value" | "then.value", _) => {
                            return Err(bad("this field takes an Integer"));
                        }
                        _ => {
                            return Err(bad(
                                "the field must be `active`, `priority`, `when.value` or `then.value`",
                            ));
                        }
                    }
                    continue;
                }
            };
            if manifest
                .modules
                .iter()
                .filter(|m| m.id == over.module)
                .count()
                > 1
            {
                return Err(ExperimentError::ModuleListedTwice {
                    scenario: scenario.name.clone(),
                    module: over.module.clone(),
                });
            }
            let used = manifest
                .modules
                .iter_mut()
                .find(|m| m.id == over.module)
                .ok_or_else(|| ExperimentError::ModuleNotUsed {
                    scenario: scenario.name.clone(),
                    module: over.module.clone(),
                })?;
            match used
                .parameters
                .iter_mut()
                .find(|(n, _)| *n == over.parameter)
            {
                Some(slot) => slot.1 = over.value.clone(),
                None => used
                    .parameters
                    .push((over.parameter.clone(), over.value.clone())),
            }
        }
        Ok(manifest)
    }

    /// Listed scenarios, then one per sweep value.
    pub fn definitions(&self) -> &[Scenario] {
        &self.scenarios
    }

    pub fn scenarios(&self) -> Vec<&str> {
        self.scenarios.iter().map(|s| s.name.as_str()).collect()
    }

    pub fn seeds(&self) -> &[u64] {
        &self.seeds
    }

    /// The baseline scenario under the one seed, which need not be among the file's seeds.
    pub(crate) fn baseline_under(&self, seed: u64) -> Experiment {
        let mut one = self.clone();
        one.seeds = vec![seed];
        one.scenarios.retain(|s| s.name == self.baseline);
        one
    }
}

/// The value as plain JSON text: `3`, `0.5`, `true`, `null`, or a bare string.
fn plain(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Float(f) => f.to_string(),
        Value::String(s) | Value::Enumeration(s) => s.clone(),
        Value::Reference(id) => serde_json::to_string(id).unwrap_or_default(),
    }
}
