//! Saving a model as text: a header line with a version and checksum, then JSON.

use econlab_kernel::{Snapshot, StepError, Value};
use serde::{Deserialize, Serialize};

use crate::error::LoadError;
use crate::manifest::Manifest;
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
        Model::open(text, catalogue, None)
    }

    /// Loads the checkpoint, then continues under `seed`: every draw after its tick uses it.
    pub fn branch(text: &str, catalogue: &[Module], seed: u64) -> Result<Model, LoadError> {
        Model::open(text, catalogue, Some(seed))
    }

    fn open(text: &str, catalogue: &[Module], seed: Option<u64>) -> Result<Model, LoadError> {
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
        let mut saved: Saved =
            serde_json::from_str(body).map_err(|error| LoadError::Unreadable(error.to_string()))?;
        if let Some(seed) = seed {
            saved.manifest.seed = seed;
        }
        let mut model = Model::start(saved.manifest, catalogue).map_err(LoadError::Manifest)?;
        model.restore(&saved.state).map_err(LoadError::Restore)?;
        Ok(model)
    }
}
