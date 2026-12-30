//! Runs every scenario on every seed and records the metrics after every `every`-th tick.

use crate::experiment::{
    DistributionSpec, FlowChange, FlowSpec, Kind, Metric, Over, STATISTICS, TotalSpec, Where,
};
use crate::output;
use crate::{Distribution, Experiment, ExperimentError};
use econlab_kernel::{Change, EntityId, Event, Status, Value, World};
use econlab_model::{LoadError, ManifestError, Model, Module};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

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
    /// The checkpoint could not be loaded, or a branch could not be started from it: `run` is
    /// the scenario and seed of that branch, `None` for the checkpoint itself.
    Load {
        run: Option<(String, u64)>,
        reason: LoadError,
    },
    /// A branched run needs at least one branch.
    NoBranches,
    /// A checkpoint tick must be a positive multiple of the experiment's `every` within its days.
    BadCheckpointTick {
        tick: u64,
        every: u64,
    },
    /// A checkpoint file could not be written.
    Checkpoint {
        reason: String,
    },
    /// A total no longer fits a whole number.
    Overflow {
        scenario: String,
        seed: u64,
        metric: String,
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
            Self::Load {
                run: Some((scenario, seed)),
                reason,
            } => {
                write!(
                    f,
                    "scenario `{scenario}` seed {seed} did not branch: {reason}"
                )
            }
            Self::Load { run: None, reason } => {
                write!(f, "the checkpoint cannot be used: {reason}")
            }
            Self::BadCheckpointTick { tick, every } => write!(
                f,
                "checkpoint tick {tick} must be a positive multiple of {every} within the run's days"
            ),
            Self::Checkpoint { reason } => write!(f, "cannot write a checkpoint: {reason}"),
            Self::NoBranches => write!(f, "a branched run needs at least one branch"),
            Self::Overflow {
                scenario,
                seed,
                metric,
            } => {
                write!(
                    f,
                    "scenario `{scenario}` seed {seed}: metric `{metric}` overflows a whole number"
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

/// Runs every scenario and seed in natural order.
pub fn run(experiment: &Experiment, catalogue: &[Module]) -> Result<String, RunError> {
    let runs = experiment.scenarios().len() * experiment.seeds().len();
    run_in_order(experiment, catalogue, &(0..runs).collect::<Vec<_>>())
}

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
    let mut slots: Vec<Option<(Vec<Json>, Vec<Json>)>> = vec![None; runs];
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
    let (rows, events): (Vec<_>, Vec<_>) = slots.into_iter().flatten().unzip();
    Ok(output::build(
        experiment,
        output::metadata(experiment),
        seeds.len(),
        rows,
        events.into_iter().flatten().collect(),
    ))
}

fn run_one(
    experiment: &Experiment,
    catalogue: &[Module],
    scenario: &str,
    seed: u64,
) -> Result<(Vec<Json>, Vec<Json>), RunError> {
    let manifest = experiment
        .manifest_for(scenario, seed)
        .map_err(RunError::Experiment)?;
    let model = Model::start(manifest, catalogue).map_err(|reason| RunError::Start {
        scenario: scenario.to_string(),
        seed,
        reason,
    })?;
    observe(experiment, model, scenario, seed, None)
}

/// One pass of the baseline scenario under `seed`, writing `<dir>/<tick>.checkpoint` after the
/// step of each absolute tick in `ticks`; returns that run's output. Bad ticks are refused first.
pub fn run_checkpointed(
    experiment: &Experiment,
    catalogue: &[Module],
    seed: u64,
    dir: &Path,
    ticks: &[u64],
) -> Result<String, RunError> {
    if let Some(&tick) = ticks
        .iter()
        .find(|&&t| t == 0 || !t.is_multiple_of(experiment.every) || t > experiment.days)
    {
        return Err(RunError::BadCheckpointTick {
            tick,
            every: experiment.every,
        });
    }
    std::fs::create_dir_all(dir).map_err(|e| RunError::Checkpoint {
        reason: format!("{}: {e}", dir.display()),
    })?;
    let one = experiment.baseline_under(seed);
    let scenario = one.baseline.as_str();
    let manifest = one
        .manifest_for(scenario, seed)
        .map_err(RunError::Experiment)?;
    let model = Model::start(manifest, catalogue).map_err(|reason| RunError::Start {
        scenario: scenario.to_string(),
        seed,
        reason,
    })?;
    let (rows, events) = observe(&one, model, scenario, seed, Some((dir, ticks)))?;
    Ok(output::build(
        &one,
        output::metadata(&one),
        1,
        vec![rows],
        events,
    ))
}

/// Steps a started model for the experiment's days, ticks counted from where the model is now,
/// and records the metrics after every `every`-th of those days.
pub(crate) fn observe(
    experiment: &Experiment,
    mut model: Model,
    scenario: &str,
    seed: u64,
    checkpoints: Option<(&Path, &[u64])>,
) -> Result<(Vec<Json>, Vec<Json>), RunError> {
    let start = model.tick();
    let overflow = |metric: &Metric| RunError::Overflow {
        scenario: scenario.to_string(),
        seed,
        metric: metric.name.clone(),
    };
    let (mut rows, mut records) = (vec![], vec![]);
    // Per metric: what it has accumulated since its last row.
    let mut window = vec![0_i64; experiment.metrics.len()];
    // Per `increases` metric: each entity's raises since its last row.
    let mut raised = vec![BTreeMap::new(); experiment.metrics.len()];
    for day in 1..=experiment.days {
        let tick = start + day;
        model.step().map_err(|error| RunError::Step {
            scenario: scenario.to_string(),
            seed,
            reason: error.to_string(),
        })?;
        let events = model.take_events();
        if let Some((dir, _)) = checkpoints.filter(|(_, ticks)| ticks.contains(&tick)) {
            let saved = model.save().map_err(|e| e.to_string()).and_then(|text| {
                let file = dir.join(format!("{tick}.checkpoint"));
                std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
            });
            saved.map_err(|reason| RunError::Checkpoint { reason })?;
        }
        for event in &events {
            if experiment.events.contains(&event.info.kind) {
                let changes = summed(event).ok_or_else(|| RunError::Overflow {
                    scenario: scenario.to_string(),
                    seed,
                    metric: format!("event {}", event.info.kind),
                })?;
                let mut record = json!({
                    "scenario": scenario, "seed": seed, "tick": event.info.tick,
                    "kind": event.info.kind, "related": event.info.related,
                    "changes": changes,
                });
                let status: Vec<Json> = event
                    .changes
                    .iter()
                    .filter_map(|change| match change {
                        Change::Status { entity, after, .. } => {
                            Some(json!([entity, status_name(*after)]))
                        }
                        _ => None,
                    })
                    .collect();
                if !status.is_empty() {
                    record["status"] = json!(status);
                }
                records.push(record);
            }
        }
        for (metric, held) in experiment.metrics.iter().zip(&mut window) {
            let daily = match metric.kind() {
                Some(Kind::Total(spec)) if spec.over == Over::Sum => {
                    total(model.world(), spec, metric.filter.as_ref())
                }
                Some(Kind::Flow(spec)) => flow(model.world(), spec, tick, &events),
                _ => continue,
            };
            *held = daily
                .and_then(|d| held.checked_add(d))
                .ok_or_else(|| overflow(metric))?;
        }
        for (metric, raises) in experiment.metrics.iter().zip(&mut raised) {
            if let Some(Kind::Increases(spec)) = metric.kind()
                && !accumulate(model.world(), spec, tick, &events, raises)
            {
                return Err(overflow(metric));
            }
        }
        if !day.is_multiple_of(experiment.every) {
            continue;
        }
        for ((metric, held), raises) in experiment.metrics.iter().zip(&mut window).zip(&mut raised)
        {
            if !day.is_multiple_of(metric.every.unwrap_or(experiment.every)) {
                continue;
            }
            let world = model.world();
            let mut ids = None;
            let values = match metric.kind() {
                Some(Kind::Count(entity_type)) => {
                    let kept = kept(world, entity_type, metric.filter.as_ref());
                    vec![(metric.name.clone(), json!(kept.len()))]
                }
                Some(Kind::Distribution(spec)) => {
                    let kept = kept(world, &spec.entity_type, metric.filter.as_ref());
                    distribution(&metric.name, &whole_numbers(world, &kept, &spec.property))
                }
                Some(Kind::Values(spec)) => {
                    let kept = kept(world, &spec.entity_type, metric.filter.as_ref());
                    let (kept_ids, values): (Vec<_>, Vec<_>) =
                        integers(world, &kept, &spec.property).into_iter().unzip();
                    if metric.ids {
                        ids = Some(kept_ids);
                    }
                    vec![(metric.name.clone(), json!(values))]
                }
                Some(Kind::Increases(spec)) => {
                    let kept = kept(world, &spec.entity_type, metric.filter.as_ref());
                    let sums: Vec<i64> = kept
                        .iter()
                        .map(|id| raises.get(id).copied().unwrap_or(0))
                        .collect();
                    raises.clear();
                    ids = Some(kept);
                    vec![(metric.name.clone(), json!(sums))]
                }
                Some(Kind::Stock(spec)) => {
                    let kept = kept(world, &spec.entity_type, None);
                    let total = kept.iter().try_fold(0_i64, |sum, &id| {
                        sum.checked_add(world.stock(id, &spec.resource).unwrap_or(0))
                    });
                    let total = total.ok_or_else(|| overflow(metric))?;
                    vec![(metric.name.clone(), json!(total))]
                }
                Some(Kind::Total(spec)) => {
                    let value = if spec.over == Over::Sum {
                        std::mem::take(held)
                    } else {
                        total(world, spec, metric.filter.as_ref())
                            .ok_or_else(|| overflow(metric))?
                    };
                    vec![(metric.name.clone(), json!(value))]
                }
                Some(Kind::Flow(_)) => vec![(metric.name.clone(), json!(std::mem::take(held)))],
                None => vec![],
            };
            for (name, value) in values {
                let mut row = json!({
                    "scenario": scenario, "seed": seed, "tick": tick,
                    "metric": name, "value": value,
                });
                if let Some(ids) = &ids {
                    row["ids"] = json!(ids);
                }
                rows.push(row);
            }
        }
    }
    Ok((rows, records))
}

/// The event's resource amounts and whole-number property changes as `[entity, name, amount]`,
/// summed per entity and name, in that order; `None` on overflow.
fn summed(event: &Event) -> Option<Vec<Json>> {
    let mut sums: BTreeMap<(EntityId, String), i64> = BTreeMap::new();
    let mut add = |entity: EntityId, name: &str, amount: i64| {
        let sum = sums.entry((entity, name.to_string())).or_insert(0);
        *sum = sum.checked_add(amount)?;
        Some(())
    };
    for change in &event.changes {
        match change {
            Change::Added {
                entity,
                resource,
                amount,
            } => add(*entity, resource, *amount)?,
            Change::Removed {
                entity,
                resource,
                amount,
            }
            | Change::Expired {
                entity,
                resource,
                amount,
            } => add(*entity, resource, amount.checked_neg()?)?,
            Change::Transferred {
                from,
                to,
                resource,
                amount,
            } => {
                add(*to, resource, *amount)?;
                add(*from, resource, amount.checked_neg()?)?;
            }
            Change::Transformed {
                entity,
                inputs,
                outputs,
            } => {
                for (name, amount) in inputs {
                    add(*entity, name, amount.checked_neg()?)?;
                }
                for (name, amount) in outputs {
                    add(*entity, name, *amount)?;
                }
            }
            Change::Property {
                entity,
                name,
                before: Value::Integer(before),
                after: Value::Integer(after),
            } => add(*entity, name, after.checked_sub(*before)?)?,
            _ => {}
        }
    }
    Some(
        sums.into_iter()
            .map(|((entity, name), amount)| json!([entity, name, amount]))
            .collect(),
    )
}

/// The living entities of the type that pass the filter (all of them when there is none).
fn kept(world: &World, entity_type: &str, filter: Option<&Where>) -> Vec<EntityId> {
    world
        .living(entity_type)
        .filter(|&id| {
            filter.is_none_or(|f| {
                let Ok(value) = world.property(id, &f.property) else {
                    return false;
                };
                if let Some(other) = &f.differs_from {
                    world.property(id, other).is_ok_and(|o| o != value)
                } else if let Some(want) = f.null {
                    (value == Value::Null) == want
                } else {
                    matches!(value, Value::Integer(n)
                        if f.at_least.is_none_or(|low| n >= low)
                            && f.at_most.is_none_or(|high| n <= high))
                }
            })
        })
        .collect()
}

/// The amounts of the flow's change in this tick's events; `None` on overflow.
fn flow(world: &World, spec: &FlowSpec, tick: u64, events: &[Event]) -> Option<i64> {
    // Setup events (tick 0, drained by the first step) precede the window.
    let events = events.iter().filter(|event| {
        event.info.tick == tick
            && spec
                .event
                .as_ref()
                .is_none_or(|kind| *kind == event.info.kind)
    });
    if spec.change == FlowChange::Events {
        return i64::try_from(events.count()).ok();
    }
    events
        .flat_map(|event| &event.changes)
        .filter_map(|change| {
            // The holder whose type the metric filters on: the receiver of a transfer, the sender for `sent`.
            let (holder, resource, amount) = match (spec.change, change) {
                (
                    FlowChange::Added,
                    Change::Added {
                        entity,
                        resource,
                        amount,
                    },
                )
                | (
                    FlowChange::Removed,
                    Change::Removed {
                        entity,
                        resource,
                        amount,
                    },
                )
                | (
                    FlowChange::Expired,
                    Change::Expired {
                        entity,
                        resource,
                        amount,
                    },
                )
                | (
                    FlowChange::Transferred,
                    Change::Transferred {
                        to: entity,
                        resource,
                        amount,
                        ..
                    },
                )
                | (
                    FlowChange::Sent,
                    Change::Transferred {
                        from: entity,
                        resource,
                        amount,
                        ..
                    },
                ) => (entity, resource.as_str(), Some(*amount)),
                (
                    FlowChange::Made,
                    Change::Transformed {
                        entity, outputs, ..
                    },
                ) => (
                    entity,
                    spec.target(),
                    outputs
                        .iter()
                        .filter(|(name, _)| name == spec.target())
                        .try_fold(0_i64, |sum, (_, amount)| sum.checked_add(*amount)),
                ),
                (FlowChange::Used, Change::Transformed { entity, inputs, .. }) => (
                    entity,
                    spec.target(),
                    inputs
                        .iter()
                        .filter(|(name, _)| name == spec.target())
                        .try_fold(0_i64, |sum, (_, amount)| sum.checked_add(*amount)),
                ),
                (FlowChange::Increase, change) => increase(change)?,
                _ => return None,
            };
            let typed = spec
                .entity_type
                .as_ref()
                .is_none_or(|t| world.type_name(*holder).is_ok_and(|name| name == t));
            (resource == spec.target() && typed).then_some(amount)
        })
        .try_fold(0_i64, |sum, amount| sum.checked_add(amount?))
}

/// A whole-number property write as (entity, property, amount it raised the value by, 0 if it
/// lowered it); `None` for any other change or on overflow of the amount.
fn increase(change: &Change) -> Option<(&EntityId, &str, Option<i64>)> {
    match change {
        Change::Property {
            entity,
            name,
            before: Value::Integer(before),
            after: Value::Integer(after),
        } => Some((entity, name, after.checked_sub(*before).map(|d| d.max(0)))),
        _ => None,
    }
}

/// Adds this tick's raises of the spec's property on entities of its type to `raises`; `false` on overflow.
fn accumulate(
    world: &World,
    spec: &DistributionSpec,
    tick: u64,
    events: &[Event],
    raises: &mut BTreeMap<EntityId, i64>,
) -> bool {
    let writes = events
        .iter()
        .filter(|event| event.info.tick == tick)
        .flat_map(|event| &event.changes)
        .filter_map(increase)
        .filter(|&(holder, name, _)| {
            name == spec.property
                && world
                    .type_name(*holder)
                    .is_ok_and(|name| name == spec.entity_type)
        });
    for (holder, _, amount) in writes {
        let sum = raises.entry(*holder).or_insert(0);
        let Some(sum_now) = amount.and_then(|a| sum.checked_add(a)) else {
            return false;
        };
        *sum = sum_now;
    }
    true
}

/// The property summed over the kept entities now; `None` on overflow.
fn total(world: &World, spec: &TotalSpec, filter: Option<&Where>) -> Option<i64> {
    let kept = kept(world, &spec.entity_type, filter);
    whole_numbers(world, &kept, &spec.property)
        .into_iter()
        .try_fold(0_i64, i64::checked_add)
}

/// The property's whole-number values over the entities.
fn whole_numbers(world: &World, ids: &[EntityId], property: &str) -> Vec<i64> {
    integers(world, ids, property)
        .into_iter()
        .map(|(_, n)| n)
        .collect()
}

/// The entities that hold a whole number of the property, with it.
fn integers(world: &World, ids: &[EntityId], property: &str) -> Vec<(EntityId, i64)> {
    ids.iter()
        .filter_map(|&id| match world.property(id, property) {
            Ok(Value::Integer(n)) => Some((id, n)),
            _ => None,
        })
        .collect()
}

/// The lowercase name a status record reports.
fn status_name(status: Status) -> &'static str {
    match status {
        Status::Created => "created",
        Status::Active => "active",
        Status::Inactive => "inactive",
        Status::Ended => "ended",
        Status::Archived => "archived",
    }
}

/// The ten statistics in Decision 3 order; all null when undefined.
fn distribution(name: &str, values: &[i64]) -> Vec<(String, Json)> {
    let d = Distribution::of(values);
    let pick = |f: fn(&Distribution) -> Json| d.as_ref().map_or(Json::Null, f);
    let stats = [
        pick(|d| json!(d.min)),
        pick(|d| json!(d.p10)),
        pick(|d| json!(d.p25)),
        pick(|d| json!(d.median)),
        pick(|d| json!(d.p75)),
        pick(|d| json!(d.p90)),
        pick(|d| json!(d.max)),
        pick(|d| json!(d.mean)),
        pick(|d| json!(d.sd)),
        pick(|d| json!(d.gini)),
    ];
    STATISTICS
        .into_iter()
        .zip(stats)
        .map(|(s, v)| (format!("{name}.{s}"), v))
        .collect()
}
