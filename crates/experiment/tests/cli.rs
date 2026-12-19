use econlab_experiment::{Experiment, run_in_order};
use econlab_mechanisms::catalogue;
use std::path::PathBuf;
use std::process::{Command, Output};

const EXPERIMENT: &str = r#"{
  "manifest": "village.json",
  "days": 2,
  "seeds": [1, 2],
  "baseline": "base",
  "scenarios": [
    {"name": "base", "overrides": []},
    {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
  ],
  "sweeps": [],
  "metrics": [{"name": "households", "count": "household"}]
}"#;

fn manifest() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .expect("example manifest")
}

/// A fresh folder holding `experiment.json` (and `village.json` unless `with_manifest` is false).
fn setup(name: &str, experiment: &str, with_manifest: bool) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    std::fs::write(dir.join("experiment.json"), experiment).expect("write experiment");
    if with_manifest {
        std::fs::write(dir.join("village.json"), manifest()).expect("write manifest");
    }
    dir
}

fn run_cli(file: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_econlab-experiment"))
        .arg(file)
        .output()
        .expect("start the command-line tool")
}

#[test]
fn prints_the_same_output_as_the_library_and_exits_zero() {
    let dir = setup("cli-ok", EXPERIMENT, true);
    let result = run_cli(&dir.join("experiment.json"));
    assert!(result.status.success(), "{:?}", result);

    let catalogue = catalogue();
    let experiment = Experiment::from_text(EXPERIMENT, &manifest(), &catalogue).expect("valid");
    let expected = run_in_order(&experiment, &catalogue, &[0, 1, 2, 3]).expect("runs");
    // The tool may end its output with a newline.
    assert_eq!(
        String::from_utf8(result.stdout).expect("UTF-8").trim_end(),
        expected.trim_end()
    );
}

#[test]
fn a_bad_override_names_itself_on_stderr_and_prints_nothing_on_stdout() {
    let bad = EXPERIMENT.replace("good_per_batch", "no_such_parameter");
    let dir = setup("cli-bad", &bad, true);
    let result = run_cli(&dir.join("experiment.json"));
    assert!(!result.status.success());
    assert!(result.stdout.is_empty(), "stdout must stay empty");
    let err = String::from_utf8(result.stderr).expect("UTF-8");
    assert!(err.contains("no_such_parameter"), "{err:?}");
}

#[test]
fn a_missing_experiment_file_or_manifest_fails() {
    let dir = setup("cli-missing-experiment", EXPERIMENT, true);
    let result = run_cli(&dir.join("absent.json"));
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());

    let dir = setup("cli-missing-manifest", EXPERIMENT, false);
    let result = run_cli(&dir.join("experiment.json"));
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}
