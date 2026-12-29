//! `econlab-experiment <experiment.json>` prints the experiment's JSON output;
//! `econlab-experiment checkpoint <experiment.json> <seed> <out-dir> <tick>...` runs the
//! baseline once under that seed, saving a checkpoint after each given tick;
//! `econlab-experiment branch <experiment.json> <checkpoint-file> <label> <count>` runs
//! every scenario from that checkpoint under `count` branch seeds;
//! `econlab-experiment patterns <roles.json> <output.json>` prints the pattern report of a
//! run's output.

use econlab_experiment::{
    Experiment, PatternRoles, manifest_path, pattern_report, run, run_branches, run_checkpointed,
};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: econlab-experiment <experiment.json>\n       \
econlab-experiment checkpoint <experiment.json> <seed> <out-dir> <tick>...\n       \
econlab-experiment branch <experiment.json> <checkpoint-file> <label> <count>\n       \
econlab-experiment patterns <roles.json> <output.json>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match output(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

enum Mode<'a> {
    Run,
    Checkpoint(u64, &'a str, Vec<u64>),
    Branch(&'a str, &'a str, u64),
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn patterns(roles: &str, output: &str) -> Result<String, String> {
    let parse = |file: &str| {
        serde_json::from_str(&read(Path::new(file))?).map_err(|e| format!("{file}: {e}"))
    };
    let roles: PatternRoles =
        serde_json::from_value(parse(roles)?).map_err(|e| format!("{roles}: {e}"))?;
    Ok(pattern_report(&parse(output)?, &roles)?.to_string())
}

fn output(args: &[String]) -> Result<String, String> {
    if let [cmd, roles, output] = args
        && cmd == "patterns"
    {
        return patterns(roles, output);
    }
    let (file, mode) = match args {
        [file] => (file, Mode::Run),
        [cmd, file, checkpoint, label, count] if cmd == "branch" => {
            let count = count
                .parse::<u64>()
                .map_err(|_| format!("`{count}` is not a whole number\n{USAGE}"))?;
            (file, Mode::Branch(checkpoint, label, count))
        }
        [cmd, file, seed, dir, ticks @ ..] if cmd == "checkpoint" && !ticks.is_empty() => {
            let number = |text: &str| {
                text.parse::<u64>()
                    .map_err(|_| format!("`{text}` is not a whole number\n{USAGE}"))
            };
            let ticks = ticks
                .iter()
                .map(|t| number(t))
                .collect::<Result<Vec<_>, _>>()?;
            (file, Mode::Checkpoint(number(seed)?, dir, ticks))
        }
        _ => return Err(USAGE.to_string()),
    };
    let file = Path::new(file);
    let text = read(file)?;
    let manifest = read(&file.with_file_name(manifest_path(&text).map_err(|e| e.to_string())?))?;
    let catalogue = econlab_mechanisms::catalogue();
    let experiment =
        Experiment::from_text(&text, &manifest, &catalogue).map_err(|e| e.to_string())?;
    match mode {
        Mode::Run => run(&experiment, &catalogue),
        Mode::Checkpoint(seed, dir, ticks) => {
            run_checkpointed(&experiment, &catalogue, seed, Path::new(dir), &ticks)
        }
        Mode::Branch(checkpoint, label, count) => run_branches(
            &experiment,
            &read(Path::new(checkpoint))?,
            label,
            count,
            &catalogue,
        ),
    }
    .map_err(|e| e.to_string())
}
