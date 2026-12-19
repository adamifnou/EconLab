//! Runs every scenario on every seed and records the metrics after each tick.

use crate::{Distribution, Experiment, ExperimentError};
use econlab_kernel::{Value, World, engine_version, hash_text};
use econlab_model::{ManifestError, Model, Module};
use serde_json::{Value as Json, json};
use std::fmt;

/// Why an experiment could not be run.
#[derive(Debug, Clone, PartialEq)]
pub enum RunError {
    Experiment(ExperimentError),
    /// `order` is not each run index exactly once.
    BadOrder {
        runs: usize,
    },
    Start {
        scenario: String,
        seed: u64,
        reason: ManifestError,
    },
    Step {
        scenario: String,
        seed: u64,
        reason: String,
    },
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Experiment(error) => error.fmt(f),
            Self::BadOrder { runs } => {
                write!(
                    f,
                    "the run order must list each of the {runs} runs exactly once"
                )
            }
            Self::Start {
                scenario,
                seed,
                reason,
            } => {
                write!(
                    f,
                    "scenario `{scenario}` seed {seed} did not start: {reason}"
                )
            }
            Self::Step {
                scenario,
                seed,
                reason,
            } => {
                write!(f, "scenario `{scenario}` seed {seed} stopped: {reason}")
            }
        }
    }
}

impl std::error::Error for RunError {}

/// Runs in the given `order` of run indices (`scenario_index * seeds + seed_index`) and returns
/// the JSON output. Rows are emitted in run-index order, so `order` cannot change the output.
pub fn run_in_order(
    experiment: &Experiment,
    catalogue: &[Module],
    order: &[usize],
) -> Result<String, RunError> {
    let scenarios = experiment.scenarios();
    let seeds = experiment.seeds();
    let runs = scenarios.len() * seeds.len();
    let mut slots: Vec<Option<Vec<Json>>> = vec![None; runs];
    if order.len() != runs || order.iter().any(|&i| i >= runs) {
        return Err(RunError::BadOrder { runs });
    }
    for &index in order {
        if slots[index].is_some() {
            return Err(RunError::BadOrder { runs });
        }
        let scenario = scenarios[index / seeds.len()];
        slots[index] = Some(run_one(
            experiment,
            catalogue,
            scenario,
            seeds[index % seeds.len()],
        )?);
    }
    let rows: Vec<Json> = slots.into_iter().flatten().flatten().collect();
    Ok(json!({ "metadata": metadata(experiment), "rows": rows }).to_string())
}

/// What a reader needs to reproduce the run; nothing that changes between identical reruns.
fn metadata(experiment: &Experiment) -> Json {
    let modules: Vec<Json> = experiment
        .manifest
        .modules
        .iter()
        .map(|m| json!({"id": m.id, "version": m.version}))
        .collect();
    json!({
        "engine": engine_version(),
        "modules": modules,
        "manifest_hash": format!("{:016x}", hash_text(&experiment.manifest.to_text())),
        "prng": "SipHash-2-4",
        "environment": format!("native {}-{}", std::env::consts::ARCH, std::env::consts::OS),
        "seeds": experiment.seeds(),
    })
}

fn run_one(
    experiment: &Experiment,
    catalogue: &[Module],
    scenario: &str,
    seed: u64,
) -> Result<Vec<Json>, RunError> {
    let manifest = experiment
        .manifest_for(scenario, seed)
        .map_err(RunError::Experiment)?;
    let mut model = Model::start(manifest, catalogue).map_err(|reason| RunError::Start {
        scenario: scenario.to_string(),
        seed,
        reason,
    })?;
    let mut rows = vec![];
    for tick in 1..=experiment.days {
        model.step().map_err(|error| RunError::Step {
            scenario: scenario.to_string(),
            seed,
            reason: error.to_string(),
        })?;
        model.take_events();
        for metric in &experiment.metrics {
            let values = match (&metric.count, &metric.distribution) {
                (Some(entity_type), _) => {
                    vec![(
                        metric.name.clone(),
                        json!(model.world().living(entity_type).count()),
                    )]
                }
                (None, Some(spec)) => distribution(
                    &metric.name,
                    &whole_numbers(model.world(), &spec.entity_type, &spec.property),
                ),
                (None, None) => vec![],
            };
            for (name, value) in values {
                rows.push(json!({
                    "scenario": scenario, "seed": seed, "tick": tick,
                    "metric": name, "value": value,
                }));
            }
        }
    }
    Ok(rows)
}

/// The property's whole-number values over the living entities of the type.
fn whole_numbers(world: &World, entity_type: &str, property: &str) -> Vec<i64> {
    world
        .living(entity_type)
        .filter_map(|id| match world.property(id, property) {
            Ok(Value::Integer(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// The ten statistics in Decision 3 order; all null when undefined.
fn distribution(name: &str, values: &[i64]) -> Vec<(String, Json)> {
    let d = Distribution::of(values);
    let pick = |f: fn(&Distribution) -> Json| d.as_ref().map_or(Json::Null, f);
    let stats = [
        ("min", pick(|d| json!(d.min))),
        ("p10", pick(|d| json!(d.p10))),
        ("p25", pick(|d| json!(d.p25))),
        ("median", pick(|d| json!(d.median))),
        ("p75", pick(|d| json!(d.p75))),
        ("p90", pick(|d| json!(d.p90))),
        ("max", pick(|d| json!(d.max))),
        ("mean", pick(|d| json!(d.mean))),
        ("sd", pick(|d| json!(d.sd))),
        ("gini", pick(|d| json!(d.gini))),
    ];
    stats
        .into_iter()
        .map(|(s, v)| (format!("{name}.{s}"), v))
        .collect()
}
