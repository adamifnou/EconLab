# 27: Close Phase 2

**Status:** ready-for-agent
**Level:** Light
**Blocked by:** 23, 24, 25, 26
**SRS:** 22 (Phase 2 exit criterion), AC-06, AC-07, AC-08, AC-09, AC-15, AC-20
**Test command:** `npm run check`

## Goal

Show, with evidence, that every Phase 2 item and its exit criterion is met, then mark the phase done.

## Scope

1. A third example, `examples/wheat-village.json`, that uses the new pieces: `materials_recipe` (bread from labour and a starting stock of wheat), `random_need` with households that differ (drawn reserves and price steps), one rule, and spread references for its people. It must pass `check` and run for 1 year.
2. A short `docs/phase-2-exit.md`: each Phase 2 item and acceptance criterion (AC-06 to AC-09, AC-15, AC-20), with the ticket, test or benchmark report that proves it.
3. A browser test that opens `wheat-village.json`, changes a parameter and runs it, as ticket 22 does for the other two.

## Acceptance criteria

- [ ] `wheat-village.json` checks ready and runs 1 year, natively and in the browser.
- [ ] `docs/phase-2-exit.md` names evidence for every item and criterion. Anything still missing is listed and raised with the user, not hidden.
- [ ] `npm run check` passes.

## Progress
