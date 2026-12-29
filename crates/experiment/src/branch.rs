//! Branching runs from a checkpoint.

use crate::output;
use crate::run::observe;
use crate::{Experiment, RunError};
use econlab_kernel::hash_text;
use econlab_model::{Model, Module};
use serde_json::json;

/// The seed of branch `index` under `label`, fixed by ADR 0004 so every platform agrees.
pub fn branch_seed(label: &str, index: u64) -> u64 {
    hash_text(&format!("{label}/{index}"))
}

/// Runs every scenario from the checkpoint under `count` branch seeds, each seed shared by all
/// scenarios. A scenario's overrides apply to the checkpoint's own manifest, so only module
/// parameters can change. Rows carry the branch seed and absolute ticks.
pub fn run_branches(
    experiment: &Experiment,
    checkpoint: &str,
    label: &str,
    count: u64,
    catalogue: &[Module],
) -> Result<String, RunError> {
    if count == 0 {
        return Err(RunError::NoBranches);
    }
    let seeds: Vec<u64> = (0..count).map(|i| branch_seed(label, i)).collect();
    let parent = Model::load(checkpoint, catalogue)
        .map_err(|reason| RunError::Load { run: None, reason })?;
    let (mut runs, mut events, mut changes) = (vec![], vec![], vec![]);
    for scenario in experiment.scenarios() {
        let changed = experiment
            .apply_overrides(scenario, parent.manifest().clone())
            .map_err(RunError::Experiment)?;
        for (i, &seed) in seeds.iter().enumerate() {
            let (model, differences) = Model::branch_changed(checkpoint, catalogue, seed, &changed)
                .map_err(|reason| RunError::Load {
                    run: Some((scenario.to_string(), seed)),
                    reason,
                })?;
            if i == 0 {
                changes.push(json!(differences.iter().map(|c| json!({
                    "module": c.module, "parameter": c.parameter, "from": c.from, "to": c.to,
                })).collect::<Vec<_>>()));
            }
            let (rows, records) = observe(experiment, model, scenario, seed, None)?;
            runs.push(rows);
            events.extend(records);
        }
    }
    let mut metadata = output::metadata(experiment);
    // The hashes describe the experiment's manifest, not the checkpoint's, so a branch has none.
    metadata
        .as_object_mut()
        .expect("an object")
        .remove("manifest_hash");
    for (entry, changes) in metadata["scenarios"]
        .as_array_mut()
        .expect("an array")
        .iter_mut()
        .zip(changes)
    {
        entry
            .as_object_mut()
            .expect("an object")
            .remove("manifest_hash");
        entry["changes"] = changes;
    }
    metadata["modules"] = json!(
        parent
            .manifest()
            .modules
            .iter()
            .map(|m| json!({"id": m.id, "version": m.version}))
            .collect::<Vec<_>>()
    );
    metadata["seeds"] = json!(seeds);
    metadata["parent"] = json!(checkpoint.lines().next().and_then(|h| h.split(' ').nth(2)));
    metadata["branch_tick"] = json!(parent.tick());
    metadata["label"] = json!(label);
    Ok(output::build(
        experiment,
        metadata,
        seeds.len(),
        runs,
        events,
    ))
}
