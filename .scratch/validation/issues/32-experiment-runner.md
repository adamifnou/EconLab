# 32: Run a manifest over many seeds and scenarios, with statistics

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 27
**SRS:** 17.1 to 17.3, 2.4, 22 (Phase 5 items brought forward), AC-05
**Test seams:** the experiment library and command-line tool in `crates/experiment/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

A new native crate `crates/experiment` with a command-line tool. An experiment file names a manifest, scenarios as parameter overrides or sweeps, a seed list shared by every scenario (common random numbers) and the metrics to record. Metrics include distribution statistics over a property among living entities of a type: min, p10, p25, median, p75, p90, max, mean, sd, and Gini for non-negative values. Output is one tidy row per scenario, seed, tick and metric, plus per-scenario mean, median, sd, percentiles, a 95% t confidence interval and paired differences.

Needed by the docking tickets (36, 43), by the direction tests the smarter-agents spec requires (39, 40, 41), and by the pattern report (42).

## Acceptance criteria

- [ ] Every scenario runs on the same seed list.
- [ ] The same experiment file gives byte-identical output, whatever order the runs execute in.
- [ ] Each output records the SRS 17.1 metadata: engine and module versions, manifest hash, seed, SipHash-2-4, environment.
- [ ] Hand-worked values: {0,0,0,10} has Gini 0.75; {1,2,3,4,5} has mean 3, sd 1.5811 and 95% CI [1.037, 4.963]; percentiles use nearest rank, as in the benchmark.
- [ ] A scenario identical to the baseline gives a paired difference of exactly 0 with a zero-width CI.
- [ ] Bad overrides or metrics are refused before any run.
- [ ] Floats appear only in derived statistics; an ADR records this.
- [ ] The output says paired seeds are a variance-reduction method, not proof of causality (SRS 17.3).
- [ ] The economist reviewer passes it.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
