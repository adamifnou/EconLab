//! Runs the benchmark and writes the report: all tiers to `docs/benchmarks/phase-2.md`, or with
//! `--quick` only the Development tier for 30 days to `target/benchmarks/quick.md`, or with
//! `--scale` only the 300,000-person tier for a year to `target/benchmarks/scale.md`. With
//! `--accounting` the village runs with the `accounting` module loaded and checking every tick,
//! writing to `scale-accounting.md`, `quick-accounting.md` or `docs/benchmarks/phase-2-accounting.md`.
//! `--bank` runs `growth_village_with_bank` (accounting included) and writes `scale-bank.md`,
//! `quick-bank.md` or `docs/benchmarks/phase-2-bank.md`.

use econlab_bench::{Counting, choose, render};

#[global_allocator]
static HEAP: Counting = Counting;

fn main() -> std::io::Result<()> {
    let (plan, path) = choose(&std::env::args().collect::<Vec<_>>());
    let report = render(&plan);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, report)?;
    eprintln!("wrote {path}");
    Ok(())
}
