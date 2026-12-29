//! Ticket 106: the committed experiment files keep the starting manifest they build.
//! `manifest_for(scenario, seed)` is hashed as `output.rs` does for the manifest hash column.

use econlab_experiment::Experiment;
use econlab_kernel::hash_text;
use econlab_mechanisms::catalogue;

// Changing a pinned hash needs a stated reason in the commit message, as the fingerprint rule
// in docs/docking/lengnick-2013/README.md (fingerprint section) requires for fingerprint.txt.
// Rows: (experiment file from the repo root, scenario, seed, pinned manifest hash).
const PINNED: &[(&str, &str, u64, &str)] = &[
    (
        "docs/docking/lengnick-2013/experiments/main/0.json",
        "base",
        11746579899803239241,
        "a2e6107d3034fb8d",
    ),
    (
        "docs/docking/lengnick-2013/experiments/sens-S1/0.json",
        "sens-S1",
        5848509884249618196,
        "7bd763e0088919bc",
    ),
    (
        "docs/docking/lengnick-2013/experiments/p6/0.json",
        "drop",
        5042138222320829435,
        "a3bef8876acc8d8f",
    ),
    (
        "docs/docking/lengnick-2013/experiments/p8/0.json",
        "kappa=5",
        10561119343973444325,
        "1b6289bb4f5f13b3",
    ),
    ("docs/patterns/L.json", "base", 1, "7ba38c6dc5165377"),
    (
        "crates/experiment/tests/flagship-check.json",
        "base",
        1,
        "7b819e8cc170d51d",
    ),
];

#[test]
fn committed_experiment_files_keep_their_starting_manifest_hashes() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let catalogue = catalogue();
    let mut mismatches = Vec::new();
    for (file, scenario, seed, expected) in PINNED {
        let path = format!("{root}/{file}");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        let relative =
            econlab_experiment::manifest_path(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
        let manifest_text = std::fs::read_to_string(format!(
            "{}/{relative}",
            std::path::Path::new(&path).parent().unwrap().display()
        ))
        .unwrap_or_else(|e| panic!("{file}: manifest {relative}: {e}"));
        let experiment = Experiment::from_text(&text, &manifest_text, &catalogue)
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        let manifest = experiment
            .manifest_for(scenario, *seed)
            .unwrap_or_else(|e| panic!("{file} scenario {scenario} seed {seed}: {e}"));
        let actual = format!("{:016x}", hash_text(&manifest.to_text()));
        if actual != *expected {
            mismatches.push(format!(
                "{file}, scenario `{scenario}`, seed {seed}: expected {expected}, actual {actual}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "pinned manifest hash changed:\n{}\nIf intended, update PINNED and state the reason in the commit message.",
        mismatches.join("\n")
    );
}
