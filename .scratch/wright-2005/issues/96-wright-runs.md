# 96: Wright 2005 runs: manifest, metrics, experiment file

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 94, 95
**SRS:** 17.3
**Test seams:** `crates/experiment/tests/wright.rs` (the generated file and its fingerprint) and the runner's metric tests
**Test command:** `cargo test -p econlab-experiment --test wright`, then `npm run check`

## Goal

A manifest of Wright's economy as 94 specifies it, the metrics its statistics need (class shares, firm sizes, firm deaths, profit share, incomes, wealth, profit rates, recession lengths), and an experiment file with the pre-registered seeds and lengths. A short pilot run checks that the outputs are sane before ticket 97.

## Acceptance criteria

- [ ] The manifest follows 94 exactly; any deviation is a dated amendment to the protocol.
- [ ] Every statistic in 94 can be computed from the runner's output.
- [ ] The experiment file is generated, not hand-written, and fingerprinted.
- [ ] A pilot of one seed is reported with no comparison against the paper.

## Comments

**Economist triage (2026-12-28):** Ready-for-agent, Standard. Per-actor income and wealth, and per-firm r_i and w_i, use `values` metrics from 95's yearly accumulators. Class counts and GDP X_t are yearly totals; demises are monthly counts. Check the output size first: 1,000 actors × years × seeds. The fits (OLS, MLE) belong in 97's analysis, not the runner. Pilot: one seed for 100 years, reporting only that Σm+V=100,000 every month and that classes, firms and demises are non-zero.
