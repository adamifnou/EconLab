# 48: The experiment runner measures stocks and flows, samples, and overrides rules

**Status:** needs-triage
**Level:** Standard
**Blocked by:** none
**SRS:** 16.4, 16.5, 17.2, 17.3
**Test seams:** `crates/experiment` through its public `Experiment` and `run` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

The flagship study had to build its own driver (`docs/research/2026-12-19-flagship/probe/`), because the runner (`crates/experiment/src/run.rs`) can only count entities or take a distribution of a whole-number property (report §7.2–7.3). Add:

1. Stock metrics: a resource's total held by an entity type (bread held by bakeries, money by households).
2. Flow metrics: totals of a kind of event over a window (labour hired, bread sold, money paid as wages).
3. A sampling interval, so a 30-year run records one row per window rather than every tick.
4. Scenario overrides of rules (active or not, values), and of starting groups, so one manifest serves every scenario.

May be split at delivery.

## Acceptance criteria

- [ ] On the flagship baseline, the runner's stock and flow metrics equal the probe's on the same seeds (`results/*.csv.gz`).
- [ ] A sampling interval of n records one row per n ticks, with flows summed over the window.
- [ ] A scenario can switch a rule off or change its values, and the output names the override.
- [ ] Output is deterministic.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.

## Progress
