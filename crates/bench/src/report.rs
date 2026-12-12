//! Plans the runs, measures them and renders the report (ticket 18, sections 3 and 4).

use std::fmt::Write;
use std::process::Command;

use econlab_kernel::Status;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

use crate::clock::Stopwatch;
use crate::scenario::{
    AGE_ROWS, BUSINESS, EACH_EATS, ISSUED_PER_DAY, PRICE, SEED, WAGE, YEAR, growth_village,
};
use crate::{live_bytes, median, peak_bytes, percentile, reset_peak};

/// One hour, the AC-20 target, in microseconds.
const TARGET_MICROS: u64 = 3_600_000_000;
const DECADES_PEOPLE: usize = 10_000;
const DECADES_YEARS: u64 = 50;
const NOT_RUN: &str = "not run in --quick";

/// A tier: its name, people and days.
type Tier = (&'static str, usize, u64);

/// What to run. The full benchmark and `--quick` differ only by plan.
pub struct Plan {
    tiers: Vec<Tier>,
    decades: bool,
    /// Print progress to stderr.
    pub progress: bool,
}

impl Plan {
    pub fn full() -> Self {
        let year = YEAR as u64;
        Self {
            tiers: vec![
                ("Development", 100, year),
                ("Initial target", 1_000, year),
                ("Medium", 10_000, year),
                ("Advanced", 50_000, 30),
            ],
            decades: true,
            progress: true,
        }
    }

    pub fn quick() -> Self {
        Self {
            tiers: vec![("Development", 100, 30)],
            decades: false,
            progress: false,
        }
    }
}

struct Tick {
    micros: u64,
    events: u64,
}

struct TierResult {
    name: &'static str,
    people: usize,
    days: u64,
    micros: Vec<u64>,
    save_micros: u64,
    load_micros: u64,
    checkpoint_bytes: usize,
    peak_heap: u64,
}

struct Year {
    micros: u64,
    median: u64,
    p95: u64,
    heap: u64,
    living: usize,
    ended: usize,
    events: u64,
}

struct Decades {
    total_micros: u64,
    years: Vec<Year>,
}

fn step(model: &mut Model) -> Tick {
    let watch = Stopwatch::start();
    model.step().expect("every day's checks pass");
    let micros = watch.micros();
    Tick {
        micros,
        events: model.take_events().len() as u64,
    }
}

fn start(people: usize) -> Model {
    Model::start(growth_village(people), &catalogue()).expect("the scenario starts")
}

fn run_tier((name, people, days): Tier) -> TierResult {
    reset_peak();
    let mut model = start(people);
    let micros = (0..days).map(|_| step(&mut model).micros).collect();
    let watch = Stopwatch::start();
    let saved = model.save().expect("the model saves");
    let save_micros = watch.micros();
    let watch = Stopwatch::start();
    Model::load(&saved, &catalogue()).expect("the checkpoint loads");
    let load_micros = watch.micros();
    TierResult {
        name,
        people,
        days,
        micros,
        save_micros,
        load_micros,
        checkpoint_bytes: saved.len(),
        peak_heap: peak_bytes(),
    }
}

fn run_decades(progress: bool) -> Decades {
    let mut model = start(DECADES_PEOPLE);
    let total = Stopwatch::start();
    let mut years = Vec::new();
    for year in 1..=DECADES_YEARS {
        let year_watch = Stopwatch::start();
        let mut micros = Vec::new();
        let mut events = 0;
        for _ in 0..YEAR {
            let tick = step(&mut model);
            micros.push(tick.micros);
            events += tick.events;
        }
        let micros_of_year = year_watch.micros();
        let (mut living, mut ended) = (0, 0);
        let world = model.world();
        for id in world.entity_ids() {
            match world.status(id) {
                Ok(Status::Ended | Status::Archived) => ended += 1,
                Ok(_) => living += 1,
                Err(_) => {}
            }
        }
        years.push(Year {
            micros: micros_of_year,
            median: median(&micros),
            p95: percentile(&micros, 95),
            heap: live_bytes(),
            living,
            ended,
            events,
        });
        if progress {
            eprintln!("decades: year {year} of {DECADES_YEARS} done");
        }
    }
    Decades {
        total_micros: total.micros(),
        years,
    }
}

/// The output of a command, trimmed, or "unknown".
fn ask(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn machine(out: &mut String) {
    let memory = match ask("sysctl", &["-n", "hw.memsize"]).parse::<u64>() {
        Ok(bytes) => format!("{} MiB", bytes / 1_048_576),
        Err(_) => "unknown".to_string(),
    };
    let os = match ask("sw_vers", &["-productVersion"]).as_str() {
        "unknown" => ask("uname", &["-sr"]),
        version => format!("macOS {version}"),
    };
    let _ = write!(
        out,
        "## Machine\n\n| | |\n|---|---|\n| Chip | {} |\n| Memory | {memory} |\n| OS | {os} |\n\
         | Rust | {} |\n| Commit | {} |\n| Date | {} |\n\n",
        ask("sysctl", &["-n", "machdep.cpu.brand_string"]),
        ask("rustc", &["--version"]),
        ask("git", &["rev-parse", "--short", "HEAD"]),
        ask("date", &["-u", "+%F"]),
    );
}

fn scenario(out: &mut String) {
    let (invest, wear, founding, keep) = BUSINESS;
    let _ = writeln!(
        out,
        "## Scenario\n\n`growth_village(people)`: one adult per household, all aged 25 at the \
         start; a bakery, a bank and a state; issued money, adjusting prices, population and \
         business. Times are whole microseconds.\n\n| Parameter | Value |\n|---|---|\n\
         | Seed | {SEED} |\n| Bread eaten per household per day | {EACH_EATS} |\n\
         | Starting wage, starting price | {WAGE}, {PRICE} |\n\
         | Issued to the bakery per day | {ISSUED_PER_DAY} |\n\
         | Ticks in a year | {YEAR} |\n\
         | Business: invest, wear, founding, keep per hour | {invest}, {wear}, {founding}, {keep} |\n\
         | First bakery's capital, money | people x 3/4 (at least 10), capital x 8 x wage |"
    );
    for (from, births, deaths, need, hours) in AGE_ROWS {
        let _ = writeln!(
            out,
            "| Age from {from}: births, deaths per 100,000 a year; need; hours | \
             {births}, {deaths}; {need}; {hours} |"
        );
    }
    out.push('\n');
}

fn tier_table(out: &mut String, tier: &TierResult, sustained: &str) {
    let max = tier.micros.iter().max().copied().unwrap_or(0);
    let _ = write!(
        out,
        "## {}\n\n| SRS 19.1 field | Result |\n|---|---|\n| Agent count | {} people |\n\
         | Tick duration | {} ticks run; max {max} us |\n| Median | {} us |\n| p95 | {} us |\n\
         | Memory consumption | peak heap {} bytes |\n\
         | Checkpoint duration | save {} us, load {} us, size {} bytes |\n\
         | Sustained execution behaviour | {sustained} |\n\n",
        tier.name,
        tier.people,
        tier.days,
        median(&tier.micros),
        percentile(&tier.micros, 95),
        tier.peak_heap,
        tier.save_micros,
        tier.load_micros,
        tier.checkpoint_bytes,
    );
}

fn decades_section(out: &mut String, decades: Option<&Decades>) {
    out.push_str("## Decades\n\n");
    let Some(decades) = decades else {
        let _ = write!(out, "{NOT_RUN}.\n\n");
        return;
    };
    let _ = write!(
        out,
        "{DECADES_PEOPLE} people, {DECADES_YEARS} years. Total wall time {} us.\n\n\
         | Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |\n\
         |---:|---:|---:|---:|---:|---:|---:|---:|\n",
        decades.total_micros
    );
    for (number, year) in decades.years.iter().enumerate() {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            number + 1,
            year.micros,
            year.median,
            year.p95,
            year.heap,
            year.living,
            year.ended,
            year.events
        );
    }
    out.push('\n');
}

fn verdict(out: &mut String, decades: Option<&Decades>) {
    out.push_str("## AC-20 verdict\n\n");
    let years = decades.and_then(|d| Some((d, d.years.first()?, d.years.last()?)));
    let Some((decades, first, last)) = years else {
        let _ = write!(
            out,
            "{NOT_RUN}. The 50-year run decides AC-20, so there is no verdict.\n\n"
        );
        return;
    };
    let seconds = decades.total_micros / 1_000_000;
    let time = if decades.total_micros <= TARGET_MICROS {
        "PASS"
    } else {
        "FAIL"
    };
    let _ = writeln!(
        out,
        "- Time: {DECADES_YEARS} years at {DECADES_PEOPLE} people took {seconds} s against the \
         one-hour target (3,600 s): {time}."
    );
    let heap_growth = last.heap.saturating_sub(first.heap);
    let ended_growth = last.ended.saturating_sub(first.ended) as u64;
    let living_change = last.living.abs_diff(first.living);
    let per_ended = heap_growth.checked_div(ended_growth);
    let _ = writeln!(
        out,
        "- Memory: live heap went from {} bytes (year 1) to {} bytes (year {DECADES_YEARS}), \
         a growth of {heap_growth} bytes. Over the same years ended entities went from {} to \
         {} (+{ended_growth}) and living entities from {} to {} (change {living_change}).",
        first.heap, last.heap, first.ended, last.ended, first.living, last.living
    );
    let _ = match per_ended {
        Some(bytes) => writeln!(
            out,
            "- Heap growth per newly ended entity: {bytes} bytes. If the living count is \
             level, ended entities' records (ticket 17's known limit) explain the growth; \
             heap growth beyond that cost would show as a per-entity figure far above the \
             size of one entity record."
        ),
        None => writeln!(
            out,
            "- No entity ended, so ended records cannot explain any growth."
        ),
    };
    out.push('\n');
}

/// Runs the plan and renders the report.
pub fn render(plan: &Plan) -> String {
    let mut out = String::from("# EconLab Phase 2 benchmark\n\n");
    machine(&mut out);
    scenario(&mut out);
    for &tier in &plan.tiers {
        if plan.progress {
            eprintln!("{}: {} people, {} days", tier.0, tier.1, tier.2);
        }
        let sustained = if plan.decades { "see Decades" } else { NOT_RUN };
        tier_table(&mut out, &run_tier(tier), sustained);
    }
    let decades = plan.decades.then(|| run_decades(plan.progress));
    decades_section(&mut out, decades.as_ref());
    out.push_str(
        "## UI responsiveness\n\nnot yet measurable: there is no UI (it comes in item 7).\n\n",
    );
    verdict(&mut out, decades.as_ref());
    out.push_str("Tiers are measured results, not supported capacities (SRS 19.1).\n");
    out
}

/// The Development tier for 30 days, rendered as a report.
pub fn quick_report() -> String {
    render(&Plan::quick())
}
