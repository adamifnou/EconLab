# 42: Pattern measurements and a multi-seed pattern report

**Status:** resolved
**Level:** Standard (with an economist review criterion)
**Blocked by:** 103 (30, 32, 39, 40, 41 resolved)
**Blocks:** 104
**SRS:** 16.4, 17.3, 2.2
**Test seams:** pure measures in `crates/experiment/src/patterns.rs`, tested in `crates/experiment/tests/patterns.rs` (confirmed by the Master, 2026-12-29)
**Test command:** `cargo test`

## Goal

Generic metric definitions for the spec's four patterns: price dispersion and price-spell length; cycle amplitude and autocorrelation of band-filtered output and employment, with no outside shock; wealth Gini against income Gini; firm-size distribution and exit hazard by age. Runs: 100 seeds × 50 years, with parameters fixed before running. The measures, criteria and runs are pre-registered in `docs/patterns/pre-registration.md`. This ticket covers run L (Lengnick ic1) and patterns 1–4. Pattern 5, the exit hazard, is ticket 104.

## Acceptance criteria

- [x] No code names a model property.
- [x] Each measure has hand-worked tests.
- [x] Criteria are pre-registered (`docs/patterns/pre-registration.md`, committed before any run). Example: wealth Gini minus income Gini > 0 with a 95% CI excluding 0; young firms' exit hazard exceeds old firms', paired across seeds.
- [x] `docs/patterns/` reports each pattern as observed or not observed, without tuning.
- [x] The economist reviewer passes the report.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. Pre-registration by the economist on the user's delegation (2026-12-29). No single model shows all four patterns: Lengnick ic1 (L) has no firm exit, and the plan village (V) has no firm sizes. L is judged on patterns 1–4 and V on the exit hazard only. Autocorrelation is reported without a criterion (Slutsky–Yule), and a periodogram peak is tested instead.
3. **The user's decisions (2026-12-29):** split the runner data into ticket 103, delivered first. Both runs use 100 seeds. V's run takes two hours or more, so it moves to ticket 104, after the build.

## Progress

Plan (Master, 2026-12-29): pure measures in `patterns.rs`, then a per-seed report over the runner's output, then a `patterns` CLI command, then the experiment file for run L, the run, and the report in `docs/patterns/`.

- [x] `price_dispersion`: population CV across sellers.
- [x] `change_share`: pooled share of seller-month price changes.
- [x] `band_log_ratios`: periodogram power in the cycle band against the low and high bands.
- [x] `baxter_king`: band-pass filter with zero-sum symmetric weights.
- [x] `lag1_autocorrelation` and `population_sd` of a series.
- [x] `share_below_mean` and `top_share` of firm sizes.
- [x] `seed_measures`: one seed's measures from runner rows after burn-in, price paths keyed by id.
- [x] `pattern_report`: Summary per measure across seeds and the five pre-registered verdicts.
- [x] CLI `patterns <roles.json> <output.json>` prints the report.
- [x] Review: band edges, verdict thresholds and report wiring pinned by tests; malformed role rows refused.
- [x] Run L (100 seeds, commit 8c7b24c) and `docs/patterns/report-L.md`: prices, inequality and firm sizes observed; booms and busts not observed. Economist passed the report after one fix (dividends weight by money held).
