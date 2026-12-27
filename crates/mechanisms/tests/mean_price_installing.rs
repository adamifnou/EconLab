//! `mean_price` refuses to install when what it uses is missing or wrong.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::mean_price::manifest_with_prices;
use common::{change_property, set_parameter, without_property};

const MODULE: &str = "mean_price";

/// Asserts the refusal is an install refusal by the module whose message contains `word`.
fn assert_refused(case: &str, change: impl FnOnce(&mut Manifest), word: &str) {
    let mut manifest = manifest_with_prices(&[10, 11]);
    change(&mut manifest);
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, MODULE, "{case}: {reason}");
            assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
        }
        other => panic!("{case}: expected an install refusal, got {:?}", other.err()),
    }
}

fn text(manifest: &mut Manifest, name: &str, value: &str) {
    set_parameter(manifest, MODULE, name, Value::String(value.into()));
}

#[test]
fn it_refuses_a_missing_type_or_property_an_immutable_mean_and_an_every_not_in_the_calendar() {
    assert_refused("agent missing", |m| text(m, "agent", "nowhere"), "nowhere");
    assert_refused(
        "seller missing",
        |m| text(m, "seller", "nowhere"),
        "nowhere",
    );
    assert_refused(
        "price missing",
        |m| {
            without_property(m, "bakery", "price");
            for group in &mut m.initial {
                group.values.retain(|(known, _)| known != "price");
            }
        },
        "price",
    );
    assert_refused(
        "mean missing",
        |m| without_property(m, "household", "mean"),
        "mean",
    );
    assert_refused(
        "mean immutable",
        |m| change_property(m, "household", "mean", |p| p.mutable = false),
        "mean",
    );
    assert_refused(
        "every unknown",
        |m| text(m, "every", "fortnight"),
        "fortnight",
    );
    let mut manifest = manifest_with_prices(&[10, 11]);
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == MODULE)
        .unwrap();
    used.parameters.retain(|(name, _)| name != "every");
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::MissingParameter { module, parameter }) => {
            assert_eq!((module.as_str(), parameter.as_str()), (MODULE, "every"));
        }
        other => panic!(
            "every omitted: expected MissingParameter, got {:?}",
            other.err()
        ),
    }
}

/// `mean_price` with a `snapshot` of `mean` into `seen` listed before it, and `phase` if given.
fn with_snapshot_before(phase: Option<&str>) -> Manifest {
    let mut manifest = manifest_with_prices(&[10, 11]);
    let household = manifest
        .entity_types
        .iter_mut()
        .find(|e| e.name == "household")
        .unwrap();
    household
        .properties
        .push(common::expectations::whole("seen", None));
    let mut snapshot = common::uses("snapshot");
    snapshot.parameters = [
        "type=household",
        "from=mean",
        "to=seen",
        "every=day",
        "at=start",
    ]
    .map(|pair| {
        let (name, value) = pair.split_once('=').unwrap();
        (name.to_string(), Value::String(value.into()))
    })
    .to_vec();
    manifest.modules.insert(0, snapshot);
    if let Some(phase) = phase {
        text(&mut manifest, "phase", phase);
    }
    manifest
}

/// The phase of the `mean_price` process, and whether it runs after the `snapshot` one.
fn mean_price_phase(manifest: Manifest) -> (String, bool) {
    let model = Model::start(manifest, &catalogue()).unwrap();
    let processes = model.processes();
    let at = |name: &str| processes.iter().position(|(_, n)| n == name).unwrap();
    let snapshot = at("snapshot/household_seen");
    (
        processes[at("mean_price/mean_price")].0.clone(),
        at("mean_price/mean_price") > snapshot,
    )
}

#[test]
fn it_takes_an_optional_phase_of_information_or_planning_and_refuses_any_other() {
    let (phase, _) = mean_price_phase(with_snapshot_before(None));
    assert_eq!(phase, "information", "default");
    let (phase, _) = mean_price_phase(with_snapshot_before(Some("information")));
    assert_eq!(phase, "information", "explicit information");
    let (phase, after) = mean_price_phase(with_snapshot_before(Some("planning")));
    assert_eq!(phase, "planning");
    assert!(after, "runs after the planning module listed before it");
    match Model::start(with_snapshot_before(Some("trade")), &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, MODULE);
            assert!(reason.contains("phase"), "{reason:?} lacks phase");
        }
        other => panic!("expected an install refusal, got {:?}", other.err()),
    }
}
