//! `econlab-experiment <experiment.json>`: prints the experiment's JSON output.

use econlab_experiment::{Experiment, manifest_path, run};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(file), None) = (args.next(), args.next()) else {
        eprintln!("usage: econlab-experiment <experiment.json>");
        return ExitCode::FAILURE;
    };
    match output(Path::new(&file)) {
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

fn output(file: &Path) -> Result<String, String> {
    let read = |path: &Path| {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let text = read(file)?;
    let manifest = read(&file.with_file_name(manifest_path(&text).map_err(|e| e.to_string())?))?;
    let catalogue = econlab_mechanisms::catalogue();
    let experiment =
        Experiment::from_text(&text, &manifest, &catalogue).map_err(|e| e.to_string())?;
    run(&experiment, &catalogue).map_err(|e| e.to_string())
}
