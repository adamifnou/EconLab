# 107: Scale baseline before Phase 3

**Status:** ready-for-agent
**Level:** Standard (the economist said Light, 2026-12-31; raised by the Master with the user's approval, 2026-12-31: the `--scale` flag is production code, so it needs a failing test first)
**Blocked by:** none
**SRS:** 19.1, 22
**Test seams:** `Plan::scale()` in `crates/bench/tests/report.rs`
**Test command:** `cargo test -p econlab-bench --test report`

## Goal

Measure again the SRS 19.1 target (50 years of daily ticks, 10,000 people, every Phase 2 mechanism, under one hour) and the 300,000-person case (`docs/research/2026-12-18-econlab-assessment.md` §6 item 7), with today's mechanisms. Ticket 44 checks the balance-sheet and flow matrices every tick. Without a baseline from before it, nobody can tell what 44 costs.

SRS 19.1 (`ECONLAB_SRS.md:1511`): "Proposed target: 50 years of daily ticks, starting with 10,000 people and with every Phase 2 mechanism active, in under one hour on the user's Mac." The tier table lists "Scale target | 300,000 | Long-term target".

## Acceptance criteria

- [ ] `econlab-bench --scale` runs `Plan::scale()`: one tier, "Scale target", 300,000 people, 360 days, no Decades, writing to its own file. Seen failing first.
- [ ] `docs/benchmarks/before-44.md` gives 10,000 people for 50 years (`Plan::full()`) and 300,000 people for 1 year. For each it records release times, p95, peak heap and peak RSS (`/usr/bin/time -l`), plus the commit, chip, OS, rustc and `CARGO_BUILD_JOBS=4`, and confirms that no other job was running. It compares the results with `docs/benchmarks/phase-2.md`. `phase-2.md` stays unchanged (`docs/phase-2-exit.md` cites it).
- [ ] 300,000 people over 50 years is given as an extrapolation, with its method stated.
- [ ] Each run is alone on the machine and under 2 hours (CLAUDE.md "Machine load").

## Commands

First check `pgrep -fl "cargo|rustc|econlab-experiment|nextest"`. Then, from the repo root, run these one at a time:

- `CARGO_BUILD_JOBS=4 cargo build --release -p econlab-bench`
- `/usr/bin/time -l target/release/econlab-bench` (about 8 min)
- `/usr/bin/time -l target/release/econlab-bench --scale` (about 4 min, estimated)

## Decisions

1. The developer, on the user's request (2026-12-29). Triage: which model is "every mechanism", and the exact SRS wording of the target.

## Comments

**Economist triage (2026-12-31, on the user's request):** Status ready-for-agent, Light, no economic content, no blockers.

- **Model:** "every Phase 2 mechanism" means the four SRS 22 growth mechanisms: issued money, adjusting prices, population and business lifecycle. That is `growth_village` in `crates/bench/src/scenario.rs`, the model behind `docs/benchmarks/phase-2.md`, so the numbers compare directly.
- **10,000 people:** the existing `Plan::full()` runs this case with no code change.
- **300,000 people:** nothing runs this case today, so the ticket adds `--scale`.
- **Horizon:** the 50k tier's median was 115 ms per tick, which gives about 0.7 s per tick at 300k, about 4 minutes a year and about 3.5 h for 50 years. So measure one year only. That year includes the start-up dip (days 60–120), so no warm-up needs removing.
- **Extrapolation to 50 years:** the year-1 time × 50 × the 10k decades ratio (462 s ÷ (8.56 s × 50) ≈ 1.08), labelled as an estimate. For memory, apply the 10k heap growth (×1.47 over 50 years).
- **For ticket 44:** it must rerun the same commands on the same model.

**Master (2026-12-31):** level raised to Standard with the user's approval, because `--scale` is a behaviour change.

## Progress

- 2026-12-31: `Plan::scale()` is one tier, "Scale target", 300,000 people, 360 days, no Decades (test `scale_plan_is_one_tier_of_300_000_people_for_a_year_with_no_decades_run`).
- 2026-12-31: `choose(args)` picks the plan and file: `--scale` writes `target/benchmarks/scale.md`; `main.rs` uses it (test `command_line_flag_chooses_the_plan_and_the_output_file`).
- 2026-12-31: review fixes: the not-run label reads "not run in this plan" (test `not_run_label_names_no_flag`); `choose` test also checks `decades()`. Baseline in `docs/benchmarks/before-44.md`.
