//! `econlab-experiment <experiment.json>` prints the experiment's JSON output;
//! `econlab-experiment checkpoint <experiment.json> <seed> <out-dir> <tick>...` runs the
//! baseline once under that seed, saving a checkpoint after each given tick;
//! `econlab-experiment branch <experiment.json> <checkpoint-file> <label> <count>` runs
//! every scenario from that checkpoint under `count` branch seeds.

use econlab_experiment::{Experiment, manifest_path, run, run_branches, run_checkpointed};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: econlab-experiment <experiment.json>\n       \
econlab-experiment checkpoint <experiment.json> <seed> <out-dir> <tick>...\n       \
econlab-experiment branch <experiment.json> <checkpoint-file> <label> <count>";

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

fn output(args: &[String]) -> Result<String, String> {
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
    let read = |path: &Path| {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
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
