//! Runs the benchmark and writes the report: all tiers to `docs/benchmarks/phase-2.md`, or with
//! `--quick` only the Development tier for 30 days to `target/benchmarks/quick.md`.

use econlab_bench::{Counting, Plan, render};

#[global_allocator]
static HEAP: Counting = Counting;

fn main() -> std::io::Result<()> {
    let (plan, path) = if std::env::args().any(|arg| arg == "--quick") {
        (Plan::quick(), "target/benchmarks/quick.md")
    } else {
        (Plan::full(), "docs/benchmarks/phase-2.md")
    };
    let report = render(&plan);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, report)?;
    eprintln!("wrote {path}");
    Ok(())
}
