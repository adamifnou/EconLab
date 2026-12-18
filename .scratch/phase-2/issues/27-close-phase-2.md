# 27: Close Phase 2

**Status:** resolved
**Level:** Light
**Blocked by:** 23, 24, 25, 26, 28
**SRS:** 22 (Phase 2 exit criterion), 17.1, AC-06 to AC-09, AC-14 to AC-20
**Test seams:** none
**Test command:** `npm run check`

## Goal

Show, with evidence, that every Phase 2 item and its exit criterion is met, then mark the phase done.

## Scope

1. A third example, `examples/wheat-village.json`, that uses the new pieces: `materials_recipe` (bread from labour and a starting stock of wheat), `random_need` with households that differ (drawn reserves and price steps), one rule, and spread references for its people. It must pass `check` and run for 1 year.
2. A short `docs/phase-2-exit.md`: each Phase 2 item and acceptance criterion (AC-06 to AC-09, AC-14 to AC-20), with the ticket, test or benchmark report that proves it.
3. A browser test that opens `wheat-village.json`, changes a parameter and runs it, as ticket 22 does for the other two.

## Acceptance criteria

- [x] `examples/wheat-village.json` checks ready and runs 1 year natively and in the browser, passing the daily physical and financial checks.
- [x] Its rule matches at least one entity during the year, and reads only that entity's own properties.
- [x] `docs/phase-2-exit.md` states how long the starting wheat lasts under the recipe and what happens after it runs out, as observed, not tuned. (Nothing replenishes wheat, so this is a depletion economy; say so.)
- [x] `docs/phase-2-exit.md` names the ticket, test or benchmark that proves each Phase 2 item, the exit criterion, and AC-06 to AC-09 and AC-14 to AC-20.
- [x] It records the commit, engine version, toolchain and the two reproducibility environments the evidence came from (SRS 17.1).
- [x] It has a "Known limitations" section listing each open weakness from `docs/research/2026-12-18-econlab-assessment.md` §4.3 and W1–W5 in `.scratch/smarter-agents/spec.md`, with the ticket or phase that addresses it.
- [x] Anything still missing is listed and raised with the user, not hidden.
- [x] A browser test opens `wheat-village.json`, changes a parameter and runs it.
- [x] `npm run check` passes.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18): cover every delivered Phase 2 criterion (AC-14 to AC-19 added), make the rule non-decorative, state the wheat depletion, and add a reproducibility record and known limitations so Phase 2 is not read as validating the economics.

## Progress

- `examples/wheat-village.json` and `crates/bench/tests/wheat_village.rs`: wheat runs out on day 52, bread on day 59; the rule matches every day.
- Browser: wheat-village opens, saves byte for byte, is changed and runs a year (`editor.spec.js`, `run.spec.js`).
- `docs/phase-2-exit.md` written; the guide lists four examples.
- CI fixed: wasm is built before `svelte-check`; the chart-timing test takes the fastest of 3 runs (user's decision). Linux CI green at `a5b6586`.
- Raised with the user: AC-18 migration and AC-19 bankruptcy are deferred; the 50-year run is the benchmark scenario in code, not the growth-village file; population ignores hunger; several §4.3 weaknesses have no ticket.
