//! The experiment file: scenarios, sweeps, seeds and metrics over one manifest.

use econlab_kernel::Value;
use econlab_model::{Manifest, ManifestFileError, Module};
use serde::Deserialize;

/// Why an experiment could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ExperimentError {
    /// The experiment text is not JSON of the expected shape.
    Unreadable(String),
    Manifest(ManifestFileError),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub module: String,
    pub parameter: String,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistributionSpec {
    pub entity_type: String,
    pub property: String,
}

/// Either `count` or `distribution` is set.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    pub name: String,
    pub count: Option<String>,
    pub distribution: Option<DistributionSpec>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    /// Read by the command-line tool; the library takes the manifest text.
    #[allow(dead_code)]
    manifest: String,
    days: u64,
    seeds: Vec<u64>,
    baseline: String,
    scenarios: Vec<Scenario>,
    sweeps: Vec<Sweep>,
    metrics: Vec<Metric>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Experiment {
    pub manifest: Manifest,
    pub days: u64,
    pub baseline: String,
    pub metrics: Vec<Metric>,
    seeds: Vec<u64>,
    /// Listed scenarios, then one per sweep value.
    scenarios: Vec<Scenario>,
}

impl Experiment {
    /// Parses and expands; checking against the catalogue comes later.
    pub fn from_text(
        experiment: &str,
        manifest: &str,
        _catalogue: &[Module],
    ) -> Result<Experiment, ExperimentError> {
        let file: File = serde_json::from_str(experiment)
            .map_err(|error| ExperimentError::Unreadable(error.to_string()))?;
        let manifest = Manifest::from_text(manifest).map_err(ExperimentError::Manifest)?;
        let mut scenarios = file.scenarios;
        for sweep in &file.sweeps {
            for value in &sweep.values {
                scenarios.push(Scenario {
                    name: format!("{}={}", sweep.name, plain(value)),
                    overrides: vec![Override {
                        module: sweep.module.clone(),
                        parameter: sweep.parameter.clone(),
                        value: value.clone(),
                    }],
                });
            }
        }
        Ok(Experiment {
            manifest,
            days: file.days,
            baseline: file.baseline,
            metrics: file.metrics,
            seeds: file.seeds,
            scenarios,
        })
    }

    pub fn scenarios(&self) -> Vec<&str> {
        self.scenarios.iter().map(|s| s.name.as_str()).collect()
    }

    pub fn seeds(&self) -> &[u64] {
        &self.seeds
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
