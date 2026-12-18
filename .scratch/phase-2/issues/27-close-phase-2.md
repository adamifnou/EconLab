# 27: Close Phase 2

**Status:** ready-for-agent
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

- [ ] `examples/wheat-village.json` checks ready and runs 1 year natively and in the browser, passing the daily physical and financial checks.
- [ ] Its rule matches at least one entity during the year, and reads only that entity's own properties.
- [ ] `docs/phase-2-exit.md` states how long the starting wheat lasts under the recipe and what happens after it runs out, as observed, not tuned. (Nothing replenishes wheat, so this is a depletion economy; say so.)
- [ ] `docs/phase-2-exit.md` names the ticket, test or benchmark that proves each Phase 2 item, the exit criterion, and AC-06 to AC-09 and AC-14 to AC-20.
- [ ] It records the commit, engine version, toolchain and the two reproducibility environments the evidence came from (SRS 17.1).
- [ ] It has a "Known limitations" section listing each open weakness from `docs/research/2026-12-18-econlab-assessment.md` §4.3 and W1–W5 in `.scratch/smarter-agents/spec.md`, with the ticket or phase that addresses it.
- [ ] Anything still missing is listed and raised with the user, not hidden.
- [ ] A browser test opens `wheat-village.json`, changes a parameter and runs it.
- [ ] `npm run check` passes.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18): cover every delivered Phase 2 criterion (AC-14 to AC-19 added), make the rule non-decorative, state the wheat depletion, and add a reproducibility record and known limitations so Phase 2 is not read as validating the economics.

## Progress
