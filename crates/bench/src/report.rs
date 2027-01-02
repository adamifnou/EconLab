//! Plans the runs, measures them and renders the report (ticket 18, sections 3 and 4).

use std::fmt::Write;
use std::process::Command;

use econlab_kernel::Status;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

use crate::clock::Stopwatch;
use crate::scenario::{
    AGE_ROWS, BAKERY_CAPITAL, BAKERY_MONEY, BUSINESS, CLOSE_BELOW, EACH_EATS, HOURS_PER_CAPITAL,
    ISSUED_PER_DAY, LABOUR_PER_CAPITAL, PEOPLE_PER_BAKERY, PRICE, PRICE_CHANGE, SEED, STAKE, WAGE,
    WAGE_CHANGE, YEAR, growth_village, growth_village_with_accounting, growth_village_with_bank,
};
use crate::wear_speedup;
use crate::{live_bytes, median, peak_bytes, percentile, reset_peak};

/// One hour, the AC-20 target, in microseconds.
const TARGET_MICROS: u64 = 3_600_000_000;
const DECADES_PEOPLE: usize = 10_000;
const DECADES_YEARS: u64 = 50;
const NOT_RUN: &str = "not run in this plan";

/// A tier: its name, people and days.
type Tier = (&'static str, usize, u64);

/// What to run: the full benchmark, `--quick` or `--scale`. They differ only by plan.
pub struct Plan {
    tiers: Vec<Tier>,
    decades: bool,
    /// Run the village with the `accounting` module loaded.
    accounting: bool,
    /// Run the village with the `bank` module, which includes `accounting`.
    bank: bool,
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
            accounting: false,
            bank: false,
            progress: true,
        }
    }

    /// SRS 19.1: one tier of 300,000 people for a year. It runs for minutes, so it reports progress.
    pub fn scale() -> Self {
        Self {
            tiers: vec![("Scale target", 300_000, YEAR as u64)],
            decades: false,
            accounting: false,
            bank: false,
            progress: true,
        }
    }

    pub fn tiers(&self) -> &[Tier] {
        &self.tiers
    }

    pub fn decades(&self) -> bool {
        self.decades
    }

    /// Whether the village runs with `accounting` loaded.
    pub fn accounting(&self) -> bool {
        self.accounting
    }

    /// Whether the village runs with `bank` loaded.
    pub fn bank(&self) -> bool {
        self.bank
    }

    pub fn quick() -> Self {
        Self {
            tiers: vec![("Development", 100, 30)],
            decades: false,
            accounting: false,
            bank: false,
            progress: false,
        }
    }
}

/// Picks the plan and output file from the command-line flags: `--scale`, `--quick`, else full;
/// `--accounting` loads the accounting module and `--bank` the bank (over accounting); each has
/// its own file.
pub fn choose(args: &[String]) -> (Plan, &'static str) {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    let (accounting, bank) = (has("--accounting"), has("--bank"));
    let (mut plan, path) = match (has("--scale"), has("--quick"), accounting, bank) {
        (true, _, _, true) => (Plan::scale(), "target/benchmarks/scale-bank.md"),
        (true, _, true, false) => (Plan::scale(), "target/benchmarks/scale-accounting.md"),
        (true, _, false, false) => (Plan::scale(), "target/benchmarks/scale.md"),
        (false, true, _, true) => (Plan::quick(), "target/benchmarks/quick-bank.md"),
        (false, true, true, false) => (Plan::quick(), "target/benchmarks/quick-accounting.md"),
        (false, true, false, false) => (Plan::quick(), "target/benchmarks/quick.md"),
        (false, false, _, true) => (Plan::full(), "docs/benchmarks/phase-2-bank.md"),
        (false, false, true, false) => (Plan::full(), "docs/benchmarks/phase-2-accounting.md"),
        (false, false, false, false) => (Plan::full(), "docs/benchmarks/phase-2.md"),
    };
    plan.accounting = accounting;
    plan.bank = bank;
    (plan, path)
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
    /// Peak heap while saving and loading.
    checkpoint_peak_heap: u64,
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

/// Live heap and entity counts at one moment.
pub struct HeapSample {
    pub heap: u64,
    pub living: u64,
    pub ended: u64,
}

impl HeapSample {
    fn entities(&self) -> u64 {
        self.living.saturating_add(self.ended)
    }

    fn per_entity(&self) -> u64 {
        self.heap.checked_div(self.entities()).unwrap_or(0)
    }
}

/// AC-20 memory: heap growth is explained when it stays within the cost of the entities added
/// (at the first sample's bytes per entity) and the living population stays within 50%.
pub fn heap_explained(first: &HeapSample, last: &HeapSample) -> bool {
    let added = last.entities().saturating_sub(first.entities());
    let bound = added
        .checked_mul(first.per_entity())
        .and_then(|cost| first.heap.checked_add(cost));
    first.entities() > 0
        && (first.living / 2..=first.living + first.living / 2).contains(&last.living)
        && bound.is_some_and(|bound| last.heap <= bound)
}

impl Year {
    fn sample(&self) -> HeapSample {
        HeapSample {
            heap: self.heap,
            living: self.living as u64,
            ended: self.ended as u64,
        }
    }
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

fn start(people: usize, plan: &Plan) -> Model {
    let manifest = match (plan.bank, plan.accounting) {
        (true, _) => growth_village_with_bank(people),
        (false, true) => growth_village_with_accounting(people),
        (false, false) => growth_village(people),
    };
    Model::start(manifest, &catalogue()).expect("the scenario starts")
}

fn run_tier((name, people, days): Tier, plan: &Plan) -> TierResult {
    reset_peak();
    let mut model = start(people, plan);
    let micros = (0..days).map(|_| step(&mut model).micros).collect();
    // Read before the checkpoint, so memory consumption is the running model only.
    let peak_heap = peak_bytes();
    reset_peak();
    let watch = Stopwatch::start();
    let saved = model.save().expect("the model saves");
    let save_micros = watch.micros();
    let watch = Stopwatch::start();
    let loaded = Model::load(&saved, &catalogue()).expect("the checkpoint loads");
    let load_micros = watch.micros();
    drop(loaded);
    TierResult {
        name,
        people,
        days,
        micros,
        save_micros,
        load_micros,
        checkpoint_bytes: saved.len(),
        peak_heap,
        checkpoint_peak_heap: peak_bytes(),
    }
}

fn run_decades(plan: &Plan) -> Decades {
    let mut model = start(DECADES_PEOPLE, plan);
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
        if plan.progress {
            eprintln!("decades: year {year} of {DECADES_YEARS} done");
        }
    }
    Decades {
        // The sum of the years' tick time; counting entities is not part of it.
        total_micros: years.iter().map(|year| year.micros).sum(),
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
         | Wage change, price change per adjustment | {WAGE_CHANGE}, {PRICE_CHANGE} |\n\
         | Business: invest, wear, founding, keep per hour | {invest}, {wear}, {founding}, {keep} |\n\
         | Business: stake, close below | {STAKE}, {CLOSE_BELOW} |\n\
         | Business: hours per capital, labour per capital | {HOURS_PER_CAPITAL}, {LABOUR_PER_CAPITAL} |\n\
         | Starting bakeries | one per {PEOPLE_PER_BAKERY} people, at least one, the k-th owned by household k |\n\
         | Each starting bakery's capital, money | {BAKERY_CAPITAL}, {BAKERY_MONEY} (capital x {HOURS_PER_CAPITAL} x wage {WAGE}) |"
    );
    for (from, births, deaths, need, hours) in AGE_ROWS {
        let _ = writeln!(
            out,
            "| Age from {from}: births, deaths per 100,000 a year; need; hours | \
             {births}, {deaths}; {need}; {hours} |"
        );
    }
    out.push_str(
        "\n### Scenario notes\n\nThe population is level over 50 years only because everyone \
         starts at 25; each newborn has about 0.58 children, so in the long run it falls. Issued \
         money grows linearly and piles up in households. Adults offer 8 hours but need 6, so \
         wages and prices drift down toward their floor. The adjusting-prices mechanism still \
         runs every tick. The village starts with one bakery per 100 people. Larger villages go \
         through a start-up dip: at 10,000 people, unmet need briefly reaches about 80% around \
         day 60 while wages hit their floor before prices do, recovering by day 120, with later \
         dips near 40%, so the one-year tiers include it.\n\n",
    );
}

fn tier_table(out: &mut String, tier: &TierResult, sustained: &str) {
    let max = tier.micros.iter().max().copied().unwrap_or(0);
    let _ = write!(
        out,
        "## {}\n\n| SRS 19.1 field | Result |\n|---|---|\n| Agent count | {} people |\n\
         | Tick duration | {} ticks run; max {max} us |\n| Median | {} us |\n| p95 | {} us |\n\
         | Memory consumption | peak heap {} bytes |\n\
         | Checkpoint duration | save {} us, load {} us, size {} bytes, peak heap during save and load {} bytes |\n\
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
        tier.checkpoint_peak_heap,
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
        "{DECADES_PEOPLE} people, {DECADES_YEARS} years. Total tick time {} us. A year is {YEAR} ticks, so this is {} daily ticks (SRS 19.1 says 50 years of daily ticks; 50 x 365 = 18,250 is 1.4% more).\n\n\
         | Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |\n\
         |---:|---:|---:|---:|---:|---:|---:|---:|\n",
        decades.total_micros,
        DECADES_YEARS * YEAR as u64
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
    let seconds = decades.total_micros.div_ceil(1_000_000);
    let time = if decades.total_micros <= TARGET_MICROS {
        "PASS"
    } else {
        "FAIL"
    };
    let _ = writeln!(
        out,
        "- Time: {DECADES_YEARS} years at {DECADES_PEOPLE} people took {seconds} s (rounded up) against the \
         one-hour target (3,600 s): {time}."
    );
    let (first, last) = (first.sample(), last.sample());
    let per_entity = first.per_entity();
    let added = last.entities().saturating_sub(first.entities());
    let heap_growth = last.heap.saturating_sub(first.heap);
    let memory = if heap_explained(&first, &last) {
        "PASS"
    } else {
        "FAIL"
    };
    let _ = writeln!(
        out,
        "- Memory: year 1 heap {} bytes over {} living + {} ended entities is {per_entity} bytes \
         per entity. By year {DECADES_YEARS}, {added} entities were added and heap grew \
         {heap_growth} bytes (bound {} bytes); living went from {} to {} (must stay within \
         50%): {memory}.",
        first.heap,
        first.living,
        first.ended,
        added.saturating_mul(per_entity),
        first.living,
        last.living
    );
    let overall = if time == "PASS" && memory == "PASS" {
        "PASS"
    } else {
        "FAIL"
    };
    let _ = writeln!(out, "- AC-20 overall (time and memory): {overall}.");
    out.push('\n');
}

fn wear_section(out: &mut String) {
    let (loop_micros, step_micros) = wear_speedup();
    let _ = write!(
        out,
        "## Wear\n\nOne business holding 10,000,000 units of capital at wear 50 in 100,000 (fastest of \
         several runs).\n\n| | Time |\n|---|---|\n| unit loop at 10,000,000 units | {loop_micros} us |\n\
         | business wear step | {step_micros} us |\n\nspeed-up: {}x (the target is at least 100x).\n\n",
        loop_micros / step_micros.max(1)
    );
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
        tier_table(&mut out, &run_tier(tier, plan), sustained);
    }
    let decades = plan.decades.then(|| run_decades(plan));
    decades_section(&mut out, decades.as_ref());
    wear_section(&mut out);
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
