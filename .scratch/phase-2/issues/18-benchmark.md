# 18: The benchmark: how fast, how big, how long

**Status:** resolved
**Level:** Standard
**Blocked by:** 17
**SRS:** 3.2, 19.1, 22 (Phase 2, item 5), AC-20
**ADRs:** 0001, 0002, 0003
**Test seams:** the public interface of a new package, `econlab-bench`, called natively from `crates/bench/tests/`.
**Test command:** `cargo test`

## Goal

EconLab measures itself. One command runs a growing economy at several sizes and for 50 years, and writes a report with the numbers SRS 19.1 asks for. Phase 2's performance claims then rest on measurements, not on hopes.

## Why now

It is the last part of the fifth item of Phase 2 (SRS 22). Ticket 17 made long runs bounded: untaken events can be limited, and ended entities cost nothing per tick. What's left is to measure it. AC-20 asks for a 50-year run within the target, with memory that does not grow with the length of the run. SRS 19.1 forbids claiming a population size without a measured benchmark.

## The idea

A new package, `crates/bench`, holds:

- **A scenario:** `growth_village(people)` builds a village of about `people` people with every Phase 2 mechanism active: issued money, adjusting prices, population and business, together with the Phase 1 modules they need. Birth and death chances are set so that the population stays roughly level, so a 50-year run measures the same size throughout.
- **A binary:** `cargo run --release -p econlab-bench` runs the measurements below and writes a markdown report.
- **Measurement helpers:** whole-number statistics and a memory counter, small enough to test.

The kernel, the modules and the model do not change. The benchmark is the only code allowed to read the clock, since it measures time and does not simulate it (ADR 0002). It does so with a narrowly scoped clippy allow.

## Scope

### 1. Measuring

| Function | What it does |
|---|---|
| `median(&[u64]) -> u64`, `percentile(&[u64], p: u64) -> u64` | Nearest-rank statistics on whole microseconds. `p` is in whole percent. An empty slice gives 0. |
| A counting global allocator | Live heap bytes now, and the peak since the last reset. It uses no new dependency. It measures heap, not the resident size the OS reports. |

### 2. The scenario

`growth_village(people: usize) -> Manifest`, with a fixed seed:
- It validates and starts with `Model::start` for every tier size.
- Physical and financial checks hold on every day, as in every other village.
- Its parameters are chosen for a level population and an economy that keeps running: businesses keep opening and closing, and money keeps circulating. They are written down in the report.

### 3. The runs

Each run uses a release build, takes events every tick (counting them and storing nothing), and records only whole numbers.

| Run | People | Length | Measures |
|---|---:|---|---|
| Development | 100 | 1 year | tick median, p95 and max; checkpoint save and load time and size; peak heap |
| Initial target | 1,000 | 1 year | same |
| Medium | 10,000 | 1 year | same |
| Advanced | 50,000 | 30 days | same |
| Decades | 10,000 | 50 years | total wall time; for each simulated year: wall time, tick median and p95, live heap, living and ended entities, events produced |

The binary takes `--quick` to run only the Development tier for 30 days. It is for checking that the binary still works, not for measuring.

### 4. The report

The binary writes `docs/benchmarks/phase-2.md`:
- the machine (chip, memory, OS), the Rust version, the commit and the date;
- the scenario's parameters;
- a table per tier, with the SRS 19.1 fields: agent count, tick duration, median, p95, memory, checkpoint duration, and sustained behaviour from the Decades run;
- UI responsiveness marked *not yet measurable: there is no UI* (it comes in item 7);
- a verdict on AC-20: the time against the one-hour target, and whether live heap grows with the length of the run beyond what ended entities' records explain (a known limit of ticket 17);
- the tiers stated as measured results, never as supported capacities (SRS 19.1).

The Master runs the full benchmark once on the user's Mac and commits the report.

## Interface

New package `econlab-bench` (workspace member): `growth_village`, `median`, `percentile`, the allocator's counters, and the binary. Nothing in `econlab-kernel`, `econlab-mechanisms` or `econlab-model` changes.

## Design limits

- The kernel stays free of economic mechanisms (SRS 3.2), of disk I/O and of the clock, and still builds for WebAssembly. `npm run check:kernel-deps` still passes.
- The bench package isn't built for WebAssembly.
- If the scenario can't be built from the existing public APIs, or if a module must change to keep a level population running for 50 years, stop and ask the user.
- Whole numbers only, timings included.
- `cargo test` stays fast: it never runs the full benchmark.

## Out of scope

- Optimising anything the benchmark shows to be slow. That needs a follow-up ticket.
- The 300,000 tier. Running every Phase 2 mechanism at that size is a later goal. The kernel-only measurement from Phase 1 still stands.
- UI responsiveness (no UI yet), browser timings and WebAssembly speed.
- Running the benchmark in CI, and alerts on regressions.
- Resident memory as the OS reports it.

## Known limits

- Timings depend on the machine and on what else it is doing. The report says which machine and when.
- Heap counting misses memory the allocator holds but hasn't handed out.
- Ended entities' records still grow memory slowly (ticket 17).

## Acceptance criteria

- [x] `median` and `percentile` give nearest-rank results on known inputs, including empty, one-element and unsorted slices, and p = 0, 50, 95 and 100.
- [x] The memory counter shows live heap rising by roughly the size of an allocation, and falling back once it is freed. Peak survives the free and resets on request.
- [x] `growth_village(n)` validates and runs 30 days with checks passing, for n = 100 and 1,000. It is deterministic: two runs with the same seed give identical checkpoints.
- [x] Over 5 simulated years at 100 people, the scenario keeps people, open businesses and money circulating: none of them reaches zero, and the population stays within ±50% of the start.
- [x] `cargo run --release -p econlab-bench -- --quick` finishes and writes a report with every SRS 19.1 field present. A test runs the quick report's generator and checks its headings.
- [x] The full benchmark has been run on the user's Mac, and `docs/benchmarks/phase-2.md` is committed with real numbers and a stated AC-20 verdict, whether it passes or fails.
- [x] (not needed: AC-20 passed) If AC-20 fails, a follow-up ticket exists that names the slow part, using the report's numbers.
- [x] The kernel depends on no economic mechanism, reads no clock, and builds for WebAssembly.
- [x] `npm run check` passes.

## Decisions

1. If AC-20 fails, the ticket is done once the report and a follow-up ticket exist. Measuring and fixing stay separate.
2. The tiers reach 50,000 people for 30 days. 300,000 waits for a later ticket.
3. The level is Standard. The `economist` reviews only the scenario's parameters, in the review step.

## Progress

- [x] `median` and `percentile`: nearest-rank, whole microseconds.
- [x] A counting global allocator: live heap and peak since reset.
- [x] `growth_village(n)`: every Phase 2 mechanism, fixed seed; starts and runs 30 days at 100 and 1,000 people, deterministic.
- [x] Five years at 100 people keep people, open bakeries and money circulating, population within ±50% (passed at once: the scenario already held it).
- [x] Runner, report and binary: `quick_report()`, `--quick` writes `target/benchmarks/quick.md`, the full run writes `docs/benchmarks/phase-2.md`; the clock lives only in `clock.rs`.
- [x] Review fix: the bakery's capital and money scale with `people`, so 1,000 people keep a bakery open (it closed on day 6 before); founding lowered to 100.
- [x] Review fix: `heap_explained` gives the AC-20 memory verdict a PASS or FAIL.
- [x] Review fix: one bakery per 100 people, so bakeries open and close within a year at 1,000 people.
- [x] Full benchmark run on an Apple M2 and committed: AC-20 PASS (50 years at 10,000 people in 463 s of tick time; heap growth within what added entities explain).
