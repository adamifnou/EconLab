//! Saving a model as text: a header line with a version and checksum, then JSON.

use econlab_kernel::{Snapshot, StepError, Value};
use serde::{Deserialize, Serialize};

use crate::error::LoadError;
use crate::manifest::{Manifest, ModuleUse};
use crate::model::Model;
use crate::module::Module;

const MAGIC: &str = "econlab-checkpoint";
const VERSION: &str = "1";

#[derive(Serialize)]
struct Save<'a> {
    manifest: &'a Manifest,
    state: &'a Snapshot,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    manifest: Manifest,
    state: Snapshot,
}

/// One module parameter that differs between two manifests; `None` means not set.
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterChange {
    pub module: String,
    pub parameter: String,
    pub from: Option<Value>,
    pub to: Option<Value>,
}

/// The module-parameter differences, in the new manifest's module order, then parameter order.
fn parameter_changes(old: &Manifest, new: &Manifest) -> Vec<ParameterChange> {
    let mut changes = vec![];
    for (position, used) in new.modules.iter().enumerate() {
        // The k-th entry of a repeatable module pairs with the k-th old entry of the same id.
        let earlier = new.modules[..position]
            .iter()
            .filter(|m| m.id == used.id)
            .count();
        let before = old.modules.iter().filter(|m| m.id == used.id).nth(earlier);
        let get = |parameters: Option<&ModuleUse>, name: &str| {
            parameters.and_then(|m| {
                m.parameters
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, v)| v.clone())
            })
        };
        let names = before
            .into_iter()
            .flat_map(|m| &m.parameters)
            .chain(&used.parameters)
            .map(|(name, _)| name);
        let mut seen: Vec<&String> = vec![];
        for name in names {
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            let (from, to) = (get(before, name), get(Some(used), name));
            if from != to {
                changes.push(ParameterChange {
                    module: used.id.clone(),
                    parameter: name.clone(),
                    from,
                    to,
                });
            }
        }
    }
    changes
}

/// FNV-1a, 64 bits.
fn checksum(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl Model {
    /// The manifest and the state as text. Refused, with the error that stopped it, if the
    /// simulation has stopped. Events are not saved: take them first.
    pub fn save(&self) -> Result<String, StepError> {
        let state = self.snapshot()?;
        // A null is only accepted where the default is null, so `start` fills it back in.
        let mut manifest = self.manifest().clone();
        for module in &mut manifest.modules {
            module.parameters.retain(|(_, value)| *value != Value::Null);
        }
        let body = serde_json::to_string(&Save {
            manifest: &manifest,
            state: &state,
        })
        .expect("plain data with string keys always serializes");
        Ok(format!(
            "{MAGIC} {VERSION} {}\n{body}",
            checksum(body.as_bytes())
        ))
    }

    /// Starts the saved manifest, then replaces its day 0 with the saved state.
    pub fn load(text: &str, catalogue: &[Module]) -> Result<Model, LoadError> {
        let saved = Saved::parse(text)?;
        Model::resume(saved.manifest.clone(), &saved.state, catalogue)
    }

    /// Loads the checkpoint, then continues under `seed`: every draw after its tick uses it.
    pub fn branch(text: &str, catalogue: &[Module], seed: u64) -> Result<Model, LoadError> {
        let saved = Saved::parse(text)?;
        let manifest = Manifest {
            seed,
            ..saved.manifest
        };
        Model::resume(manifest, &saved.state, catalogue)
    }

    /// Branches from `changed` instead of the checkpoint's own manifest, and lists what differs
    /// in module parameters. Refused if anything else differs.
    pub fn branch_changed(
        text: &str,
        catalogue: &[Module],
        seed: u64,
        changed: &Manifest,
    ) -> Result<(Model, Vec<ParameterChange>), LoadError> {
        let saved = Saved::parse(text)?;
        let without_parameters = |manifest: &Manifest| {
            let mut manifest = manifest.clone();
            for module in &mut manifest.modules {
                module.parameters.clear();
            }
            manifest
        };
        if without_parameters(changed) != without_parameters(&saved.manifest) {
            return Err(LoadError::NotAParameterChange);
        }
        // The resolved manifest of the checkpoint is what a change is measured against.
        let original = Model::start(saved.manifest, catalogue).map_err(LoadError::Manifest)?;
        let manifest = Manifest {
            seed,
            ..changed.clone()
        };
        let model = Model::resume(manifest, &saved.state, catalogue)?;
        let differences = parameter_changes(original.manifest(), model.manifest());
        Ok((model, differences))
    }

    fn resume(
        manifest: Manifest,
        state: &Snapshot,
        catalogue: &[Module],
    ) -> Result<Model, LoadError> {
        let mut model = Model::start(manifest, catalogue).map_err(LoadError::Manifest)?;
        model.restore(state).map_err(LoadError::Restore)?;
        Ok(model)
    }
}

impl Saved {
    fn parse(text: &str) -> Result<Saved, LoadError> {
        let (first, body) = text.split_once('\n').ok_or(LoadError::NotACheckpoint)?;
        let [MAGIC, version, sum] = first.split(' ').collect::<Vec<_>>()[..] else {
            return Err(LoadError::NotACheckpoint);
        };
        if version != VERSION {
            return Err(LoadError::UnsupportedVersion(version.to_string()));
        }
        if sum != checksum(body.as_bytes()) {
            return Err(LoadError::Damaged);
        }
        serde_json::from_str(body).map_err(|error| LoadError::Unreadable(error.to_string()))
    }
}
