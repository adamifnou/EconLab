# 32: Run a manifest over many seeds and scenarios, with statistics

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 27
**SRS:** 17.1 to 17.3, 2.4, 22 (Phase 5 items brought forward), AC-05
**Test seams:** the experiment library and command-line tool in `crates/experiment/tests/` (confirmed by the user 2026-12-19): (a) pure statistics functions; (b) `Experiment::from_text`, which parses and validates against the manifest and catalogue; (c) `run_in_order(experiment, order)`; (d) the command-line binary end to end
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

2. Confirmed by the user at delivery (2026-12-19): one JSON output file holding metadata, the causality note, tidy rows and per-scenario summaries; scenarios override or sweep module parameters only.

3. Experiment file (Master's design, 2026-12-19). JSON:
   ```json
   {
     "manifest": "../../examples/varied-village.json",
     "days": 30,
     "seeds": [1, 2, 3],
     "baseline": "base",
     "scenarios": [
       {"name": "base", "overrides": []},
       {"name": "big batches", "overrides": [{"module": "recipe", "parameter": "good_per_batch", "value": {"Integer": 6}}]}
     ],
     "sweeps": [{"name": "batch", "module": "recipe", "parameter": "good_per_batch", "values": [{"Integer": 3}, {"Integer": 5}]}],
     "metrics": [
       {"name": "households", "count": "household"},
       {"name": "unmet", "distribution": {"entity_type": "household", "property": "unmet"}}
     ]
   }
   ```
   - `manifest` is a path relative to the experiment file; the command-line tool reads it. The library takes both texts: `Experiment::from_text(experiment: &str, manifest: &str, catalogue: &[Module]) -> Result<Experiment, ExperimentError>`.
   - The `seed` in each run replaces the manifest's seed. Every scenario runs on every seed.
   - Each sweep value adds one scenario after the listed ones, named `<sweep name>=<value>`, the value written plainly: numbers and booleans as JSON, text bare (`batch=3`, `rule=fixed`).
   - `count` records the living entities of a type. `distribution` records `<name>.min`, `.p10`, `.p25`, `.median`, `.p75`, `.p90`, `.max`, `.mean`, `.sd`, `.gini` over a whole-number property of the living entities of a type; a statistic that is undefined (no living entities, or Gini of negative values or a zero total) is `null`.
   - Refused before any run: unknown module or parameter, a value the module refuses, unknown entity type or property, a non-whole-number property, no seeds, a repeated seed or scenario name, an unknown baseline, `days` of 0, unknown fields, a metric setting both or neither of `count` and `distribution`, a repeated metric name, colliding row names, a distribution over an optional property.
   - Rows are recorded after every tick, in the order scenario, seed, tick, metric (as listed). Summaries are per scenario, metric and tick across seeds, over the non-null values; paired differences against the baseline use the seeds where both are non-null.

## Progress
- Gini of non-negative whole numbers, exact sums (none for empty, negative or zero total).
- Distribution of whole-number values: min, nearest-rank p10–p90, max, mean, population sd, Gini.
- Summary across seeds (mean, median, sample sd, nearest-rank percentiles, 95% Student t CI) and paired differences.
- An experiment file parses and expands sweeps into scenarios after the listed ones.
- Bad overrides, metrics, seeds, scenario names, baseline and days are refused before any run; each scenario's manifest is checked with Model::start.
- run_in_order runs every scenario on every seed and records tidy rows after each tick, in run-index order.
- Output records SRS 17.1 metadata: engine, modules, manifest SipHash-2-4 fingerprint (new kernel hash_text), PRNG, environment, seeds. Byte-identical for any run order.
- Output adds per scenario, metric and tick summaries across seeds, paired differences against the baseline, and the SRS 17.3 causality note.
- Command-line tool econlab-experiment: reads the experiment and its manifest, prints the output JSON; errors go to stderr with exit 1.
- Review fix: metadata records days, metric definitions and each scenario's overrides and manifest hash (SRS 17.1).
- Review fix: refuse repeated metric names, colliding row names and distributions over optional properties.
- Review fix: the note states summaries skip nulls, CIs are per cell, unadjusted and assume independent seeds, and medians are nearest rank.
