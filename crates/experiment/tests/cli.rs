use econlab_experiment::{Experiment, PatternRoles, pattern_report, run_in_order};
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

/// The flagship study, seed 1, through the command-line tool: every pinned value (ticks 30 to 360,
/// 21 metrics) must come out of the runner unchanged. Expected values are the runner's own output,
/// kept in tests/flagship-base-seed1.csv. They matched the probe's until ticket 115 made price
/// steps round at random, and were regenerated from the runner then.
#[test]
fn flagship_base_seed_one_equals_the_pinned_runner_results_exactly() {
    let expected = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/flagship-base-seed1.csv"
    ))
    .expect("expected values");
    let mut lines = expected.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().expect("header").split(',').collect();
    let mut want = std::collections::BTreeMap::new();
    for line in lines {
        let cells: Vec<i64> = line.split(',').map(|c| c.parse().expect("whole")).collect();
        for (name, value) in header.iter().zip(&cells).skip(1) {
            want.insert((cells[0], name.to_string()), *value);
        }
    }
    assert_eq!(want.len(), 12 * 21);

    let result = run_cli(&PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/flagship-check.json"
    )));
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON");
    let mut got = std::collections::BTreeMap::new();
    for row in output["rows"].as_array().expect("rows") {
        let key = (
            row["tick"].as_i64().expect("tick"),
            row["metric"].as_str().expect("metric").to_string(),
        );
        got.insert(key, row["value"].as_i64().expect("whole value"));
    }
    let wrong: Vec<String> = want
        .iter()
        .filter(|(key, value)| got.get(*key) != Some(value))
        .map(|((tick, metric), value)| {
            format!(
                "{metric} at {tick}: want {value}, got {:?}",
                got.get(&(*tick, metric.clone()))
            )
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} mismatches, first: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
}

/// Ticket 51: one flagship experiment with the rule scenarios in it. Each scenario's rows (seed 1,
/// ticks 30 to 360, the 21 metrics of tests/flagship-check.json) equal the runner's pinned output for it,
/// kept in tests/flagship-{base,nohoard,minwage10,minwage40}-seed1.csv.
#[test]
fn flagship_rule_scenarios_equal_the_pinned_runner_results_exactly() {
    let tests = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    let flagship = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/research/2026-12-19-flagship"
    );
    let json = |path: String| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&path).expect(&path)).expect("JSON")
    };
    let rule_of = |file: &str| {
        json(format!("{flagship}/{file}"))["rules"]
            .as_array()
            .and_then(|rules| rules.iter().find(|r| r["id"] == "minimum-wage"))
            .expect("minimum-wage rule")
            .clone()
    };
    let check = json(format!("{tests}/flagship-check.json"));
    let experiment = serde_json::json!({
        "manifest": format!("{flagship}/model.json"),
        "days": 360, "every": 30, "seeds": [1], "baseline": "base",
        "scenarios": [
            {"name": "base", "overrides": []},
            {"name": "nohoard", "overrides": [
                {"rule": "alarm", "field": "active", "value": {"Boolean": false}},
                {"rule": "calm", "field": "active", "value": {"Boolean": false}}
            ]},
            {"name": "minwage10", "overrides": [{"add_rule": rule_of("model-minwage-10.json")}]},
            {"name": "minwage40", "overrides": [{"add_rule": rule_of("model-minwage-40.json")}]}
        ],
        "sweeps": [],
        "metrics": check["metrics"],
    });
    let dir = setup("cli-flagship-rules", &experiment.to_string(), false);
    let result = run_cli(&dir.join("experiment.json"));
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON");
    let mut got = std::collections::BTreeMap::new();
    for row in output["rows"].as_array().expect("rows") {
        let key = (
            row["scenario"].as_str().expect("scenario").to_string(),
            row["tick"].as_i64().expect("tick"),
            row["metric"].as_str().expect("metric").to_string(),
        );
        got.insert(key, row["value"].as_i64().expect("whole value"));
    }
    assert_eq!(got.len(), 4 * 12 * 21);

    let mut wrong = Vec::new();
    for scenario in ["base", "nohoard", "minwage10", "minwage40"] {
        let expected = std::fs::read_to_string(format!("{tests}/flagship-{scenario}-seed1.csv"))
            .expect("expected values");
        let mut lines = expected.lines().filter(|l| !l.starts_with('#'));
        let header: Vec<&str> = lines.next().expect("header").split(',').collect();
        let mut checked = 0;
        for line in lines {
            let cells: Vec<i64> = line.split(',').map(|c| c.parse().expect("whole")).collect();
            for (metric, want) in header.iter().zip(&cells).skip(1) {
                let key = (scenario.to_string(), cells[0], metric.to_string());
                checked += 1;
                if got.get(&key) != Some(want) {
                    wrong.push(format!(
                        "{scenario} {metric} at {}: want {want}, got {:?}",
                        cells[0],
                        got.get(&key)
                    ));
                }
            }
        }
        assert_eq!(checked, 12 * 21, "{scenario}");
    }
    assert!(
        wrong.is_empty(),
        "{} mismatches, first: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );

    for (scenario, money) in [
        ("base", 401345),
        ("nohoard", 432980),
        ("minwage10", 414778),
        ("minwage40", 287491),
    ] {
        let key = (scenario.to_string(), 360, "money_hh".to_string());
        assert_eq!(got.get(&key), Some(&money), "{scenario} money_hh at 360");
    }
}

/// Flagship model, seed 1, 360 days, every 30, through the command-line tool: for each pair, in
/// each of the 11 windows from ticks 30-60 to 330-360, the closing stock equals the previous
/// row's stock plus added, transferred and made, minus removed, expired, sent and used.
#[test]
fn flagship_flows_reconcile_with_the_stock_in_every_window() {
    const KINDS: [&str; 7] = [
        "added",
        "transferred",
        "made",
        "removed",
        "expired",
        "sent",
        "used",
    ];
    let pairs = [
        ("bakery", "bread"),
        ("bakery", "capital"),
        ("household", "bread"),
        ("state", "capital"),
        ("bakery", "labour"),
    ];
    let mut metrics = Vec::new();
    for (entity_type, resource) in pairs {
        let on = format!(r#""entity_type": "{entity_type}", "resource": "{resource}""#);
        metrics.push(format!(
            r#"{{"name": "{entity_type}_{resource}_stock", "stock": {{{on}}}}}"#
        ));
        for kind in KINDS {
            metrics.push(format!(
                r#"{{"name": "{entity_type}_{resource}_{kind}", "flow": {{"change": "{kind}", {on}}}}}"#
            ));
        }
    }
    // Foundings, closures and deaths (a death and a closure move the estate to an heir) must occur.
    const LIFE_EVENTS: [&str; 3] = ["found", "close", "death"];
    for kind in LIFE_EVENTS {
        metrics.push(format!(
            r#"{{"name": "events_{kind}", "flow": {{"change": "events", "event": "{kind}"}}}}"#
        ));
    }
    let experiment = format!(
        r#"{{
      "manifest": "{}/../../docs/research/2026-12-19-flagship/model.json",
      "days": 360, "every": 30,
      "seeds": [1],
      "baseline": "base",
      "scenarios": [{{"name": "base", "overrides": []}}],
      "sweeps": [],
      "metrics": [{}]
    }}"#,
        env!("CARGO_MANIFEST_DIR"),
        metrics.join(",")
    );
    let dir = setup("cli-flagship-reconcile", &experiment, false);
    let result = run_cli(&dir.join("experiment.json"));
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON");
    let mut got = std::collections::BTreeMap::new();
    for row in output["rows"].as_array().expect("rows") {
        let key = (
            row["metric"].as_str().expect("metric").to_string(),
            row["tick"].as_i64().expect("tick"),
        );
        got.insert(key, row["value"].as_i64().expect("whole value"));
    }
    let value = |metric: &str, tick: i64| -> i64 {
        *got.get(&(metric.to_string(), tick))
            .unwrap_or_else(|| panic!("no row {metric} at {tick}"))
    };
    let mut mismatches = Vec::new();
    let (mut sent_seen, mut used_seen) = (Vec::new(), Vec::new());
    for (entity_type, resource) in pairs {
        let name = |kind: &str| format!("{entity_type}_{resource}_{kind}");
        for tick in (60..=360).step_by(30) {
            let [added, transferred, made, removed, expired, sent, used] =
                KINDS.map(|kind| value(&name(kind), tick));
            let (open, close) = (
                value(&name("stock"), tick - 30),
                value(&name("stock"), tick),
            );
            let expected = open + added + transferred + made - removed - expired - sent - used;
            if close != expected {
                mismatches.push(format!(
                    "{entity_type} {resource} window ending {tick}: open {open} +added {added} \
                     +transferred {transferred} +made {made} -removed {removed} -expired {expired} \
                     -sent {sent} -used {used} = {expected}, close {close}"
                ));
            }
            if sent != 0 {
                sent_seen.push(format!("{entity_type} {resource} at {tick}"));
            }
            if used != 0 {
                used_seen.push(format!("{entity_type} {resource} at {tick}"));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} windows do not reconcile, first: {:#?}",
        mismatches.len(),
        &mismatches[..mismatches.len().min(5)]
    );
    for kind in LIFE_EVENTS {
        let name = format!("events_{kind}");
        assert!(
            (30..=360).step_by(30).any(|tick| value(&name, tick) != 0),
            "no window has a {kind} event"
        );
    }
    // The identity must not hold only because every flow is zero.
    assert!(!sent_seen.is_empty(), "no window has a nonzero sent");
    assert!(!used_seen.is_empty(), "no window has a nonzero used");
}

const CHECKPOINT_EXPERIMENT: &str = r#"{
  "manifest": "village.json",
  "days": 42,
  "every": 21,
  "seeds": [1],
  "baseline": "base",
  "scenarios": [{"name": "base", "overrides": []}],
  "sweeps": [],
  "metrics": [{"name": "households", "count": "household"}]
}"#;

/// Continuing a checkpoint under the same seed equals the run that never stopped.
#[test]
fn checkpoint_writes_files_at_the_given_ticks_and_resuming_one_reaches_the_next() {
    let dir = setup("cli-checkpoint", CHECKPOINT_EXPERIMENT, true);
    let out = dir.join("saves");
    let result = Command::new(env!("CARGO_BIN_EXE_econlab-experiment"))
        .arg("checkpoint")
        .arg(dir.join("experiment.json"))
        .arg("7")
        .arg(&out)
        .args(["21", "42"])
        .output()
        .expect("start the command-line tool");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    let output: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON");
    let rows = output["rows"].as_array().expect("rows");
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|row| row["seed"] == 7), "seed 7 only");

    // The checkpoint run's rows are the uninterrupted run's, for a metric that moves over the days.
    let moving = CHECKPOINT_EXPERIMENT.replace(
        r#"[{"name": "households", "count": "household"}]"#,
        r#"[{"name": "money", "total": {"entity_type": "household", "property": "money", "over": "end"}}]"#,
    );
    let moving_dir = setup("cli-checkpoint-rows", &moving, true);
    let saved = run_with(&[
        "checkpoint".as_ref(),
        moving_dir.join("experiment.json").as_os_str(),
        "7".as_ref(),
        moving_dir.join("saves").as_os_str(),
        "21".as_ref(),
    ]);
    let plain = setup("cli-checkpoint-plain", &moving.replace("[1]", "[7]"), true);
    let plain = run_cli(&plain.join("experiment.json"));
    let rows = |bytes: &[u8]| -> serde_json::Value {
        serde_json::from_slice::<serde_json::Value>(bytes).expect("JSON")["rows"].clone()
    };
    let money = rows(&plain.stdout);
    let distinct: std::collections::BTreeSet<String> = money
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["value"].to_string())
        .collect();
    assert!(distinct.len() > 1, "the metric must vary over the days");
    assert_eq!(rows(&saved.stdout), money);

    let at_21 = std::fs::read_to_string(out.join("21.checkpoint")).expect("21.checkpoint");
    let at_42 = std::fs::read_to_string(out.join("42.checkpoint")).expect("42.checkpoint");
    let mut model = econlab_model::Model::load(&at_21, &catalogue()).expect("loads");
    assert_eq!(model.tick(), 21, "saved after that day's step");
    assert_eq!(model.step_days(21).1, None);
    assert_eq!(model.save().expect("saves"), at_42);
}

fn run_with(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_econlab-experiment"))
        .args(args)
        .output()
        .expect("start the command-line tool")
}

#[test]
fn checkpoint_ticks_that_are_zero_off_the_every_grid_or_beyond_the_days_are_refused() {
    let dir = setup("cli-checkpoint-refused", CHECKPOINT_EXPERIMENT, true);
    let out = dir.join("saves");
    for tick in ["0", "20", "63"] {
        let result = run_with(&[
            "checkpoint".as_ref(),
            dir.join("experiment.json").as_os_str(),
            "7".as_ref(),
            out.as_os_str(),
            tick.as_ref(),
        ]);
        assert!(!result.status.success(), "tick {tick} must be refused");
        assert!(
            result.stdout.is_empty(),
            "tick {tick}: stdout must stay empty"
        );
        assert!(
            !result.stderr.is_empty(),
            "tick {tick}: a message on stderr"
        );
        let written = std::fs::read_dir(&out)
            .map(|entries| entries.count())
            .unwrap_or(0);
        assert_eq!(written, 0, "tick {tick}: no files written");
    }
}

#[test]
fn branch_prints_what_run_branches_returns_and_refuses_a_bad_checkpoint() {
    let dir = setup("cli-branch", CHECKPOINT_EXPERIMENT, true);
    let file = dir.join("experiment.json");
    let out = dir.join("saves");
    let made = run_with(&[
        "checkpoint".as_ref(),
        file.as_os_str(),
        "7".as_ref(),
        out.as_os_str(),
        "21".as_ref(),
    ]);
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let checkpoint_file = out.join("21.checkpoint");

    let result = run_with(&[
        "branch".as_ref(),
        file.as_os_str(),
        checkpoint_file.as_os_str(),
        "drought".as_ref(),
        "2".as_ref(),
    ]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(CHECKPOINT_EXPERIMENT, &manifest(), &catalogue).expect("valid");
    let checkpoint = std::fs::read_to_string(&checkpoint_file).expect("checkpoint");
    let expected =
        econlab_experiment::run_branches(&experiment, &checkpoint, "drought", 2, &catalogue)
            .expect("branches");
    assert_eq!(
        String::from_utf8(result.stdout).expect("UTF-8").trim_end(),
        expected.trim_end()
    );

    let garbage = dir.join("garbage.checkpoint");
    std::fs::write(&garbage, "not a checkpoint").expect("write");
    let bad = run_with(&[
        "branch".as_ref(),
        file.as_os_str(),
        garbage.as_os_str(),
        "drought".as_ref(),
        "2".as_ref(),
    ]);
    assert!(!bad.status.success());
    assert!(bad.stdout.is_empty());
    assert!(!bad.stderr.is_empty());
}

#[test]
fn the_checkpoint_tick_grid_is_the_experiments_every_not_a_fixed_21() {
    let every_7 = CHECKPOINT_EXPERIMENT.replace(r#""every": 21"#, r#""every": 7"#);
    let dir = setup("cli-checkpoint-every-7", &every_7, true);
    let out = dir.join("saves");
    let file = dir.join("experiment.json");
    let run = |ticks: &[&str]| {
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "checkpoint".as_ref(),
            file.as_os_str(),
            "7".as_ref(),
            out.as_os_str(),
        ];
        args.extend(ticks.iter().map(|t| std::ffi::OsStr::new(*t)));
        run_with(&args)
    };
    let refused = run(&["10"]);
    assert!(!refused.status.success(), "tick 10 is off the grid of 7");
    assert!(refused.stdout.is_empty());
    let accepted = run(&["7", "14"]);
    assert!(
        accepted.status.success(),
        "{}",
        String::from_utf8_lossy(&accepted.stderr)
    );
    assert!(out.join("7.checkpoint").exists());
    assert!(out.join("14.checkpoint").exists());
}

const ROLES: &str = r#"{
  "after_tick": 0, "prices": "p", "output": "o", "employment": "e", "wealth": "w",
  "income": "i", "sizes": "s", "short": 2.5, "long": 4.0, "k": 1, "top": 0.25
}"#;

/// One seed with every role present: two price rows, three months of output and employment, and
/// one wealth, income and size row.
fn pattern_output() -> String {
    let row = |tick: u64, metric: &str, value: serde_json::Value, ids: bool| {
        let mut r = serde_json::json!({
            "scenario": "base", "seed": 1, "tick": tick, "metric": metric, "value": value
        });
        if ids {
            r["ids"] = serde_json::json!([1, 2]);
        }
        r
    };
    let mut rows = vec![
        row(1, "p", serde_json::json!([100, 100]), true),
        row(2, "p", serde_json::json!([100, 150]), true),
        row(2, "w", serde_json::json!([1, 3]), true),
        row(2, "i", serde_json::json!([2, 2]), true),
        row(2, "s", serde_json::json!([1, 1, 2, 8]), false),
    ];
    for (tick, out, emp) in [(1, 3, 10), (2, 5, 12), (3, 4, 9)] {
        rows.push(row(tick, "o", serde_json::json!(out), false));
        rows.push(row(tick, "e", serde_json::json!(emp), false));
    }
    serde_json::json!({"metadata": {"seeds": [1]}, "rows": rows}).to_string()
}

#[test]
fn patterns_prints_the_pattern_report_of_the_roles_and_output_files() {
    let dir = setup("cli-patterns", EXPERIMENT, false);
    let (roles, output) = (dir.join("roles.json"), dir.join("output.json"));
    std::fs::write(&roles, ROLES).expect("write roles");
    std::fs::write(&output, pattern_output()).expect("write output");
    let result = run_with(&["patterns".as_ref(), roles.as_os_str(), output.as_os_str()]);
    assert!(result.status.success(), "{:?}", result);

    let printed: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON");
    let roles: PatternRoles = serde_json::from_str(ROLES).expect("roles");
    let output = serde_json::from_str(&pattern_output()).expect("output");
    assert_eq!(printed, pattern_report(&output, &roles).expect("report"));
}

#[test]
fn patterns_errors_go_to_stderr_with_nothing_on_stdout() {
    let dir = setup("cli-patterns-bad", EXPERIMENT, false);
    let (roles, output) = (dir.join("roles.json"), dir.join("output.json"));
    std::fs::write(&roles, ROLES).expect("write roles");
    // An unreadable output file, then one that is not JSON, then one with no rows for a role.
    std::fs::write(dir.join("junk.json"), "not json").expect("write junk");
    std::fs::write(&output, r#"{"metadata": {"seeds": [1]}, "rows": []}"#).expect("write output");
    // Each error is reported on stderr rather than as the usage text; the two unreadable files
    // are named.
    for (file, cause) in [
        ("missing.json", "missing.json"),
        ("junk.json", "junk.json"),
        ("output.json", ""),
    ] {
        let result = run_with(&[
            "patterns".as_ref(),
            roles.as_os_str(),
            dir.join(file).as_os_str(),
        ]);
        assert!(!result.status.success(), "{file} must fail");
        assert!(result.stdout.is_empty(), "{file}: stdout must stay empty");
        let err = String::from_utf8(result.stderr).expect("UTF-8");
        assert!(!err.starts_with("usage"), "{file}: {err:?}");
        assert!(err.contains(cause), "{file}: {err:?}");
    }
}
