# 42: Pattern measurements and a multi-seed pattern report

**Status:** ready-for-agent
**Level:** Standard (with an economist review criterion)
**Blocked by:** 30, 32, 39, 40, 41
**SRS:** 16.4, 17.3, 2.2
**Test seams:** the metric definitions in `crates/experiment/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Generic metric definitions for the spec's four patterns: price dispersion and price-spell length; cycle amplitude and autocorrelation of band-filtered output and employment, with no outside shock; wealth Gini against income Gini; firm-size distribution and exit hazard by age. Runs: 100 seeds × 50 years, with parameters fixed before running.

## Acceptance criteria

- [ ] No code names a model property.
- [ ] Each measure has hand-worked tests.
- [ ] Criteria are pre-registered. Example: wealth Gini minus income Gini > 0 with a 95% CI excluding 0; young firms' exit hazard exceeds old firms', paired across seeds.
- [ ] `docs/patterns/` reports each pattern as observed or not observed, without tuning.
- [ ] The economist reviewer passes the report.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
