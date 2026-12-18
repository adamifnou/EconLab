# 29: See average daily need next to average need in a run

**Status:** needs-triage
**Level:** Standard (proposed)
**Blocked by:** none
**SRS:** 2.2 (explicit assumptions), 16 (observability)
**Test seams:** to agree. Likely `ui/src/lib/series.ts` with vitest, and a Playwright check in `tests/browser/` running `examples/varied-village.json`.
**Test command:** `npm run test:ui`, `npm run test:browser`

## Goal

`random_need` floors a day's need at 0, so when `variation` is larger than `need`, average need rises above `need` (need 1, variation 3 averages about 1.43). The economist recommended keeping that rule but making its effect visible: chart mean `need_today` next to mean `need`, so a user sees the gap instead of mistaking it for "uncertainty raises demand". Source: `docs/research/2026-12-18-econlab-assessment.md`, appendix, recommendation 2.

## What exists already

The Run view (`ui/src/Run.svelte`) has a sum/mean switch and charts every property's mean in one "Properties" chart. With "mean" chosen, household `need` and `need_today` already appear, but in the same chart as prices, wages and money, whose scales are hundreds of times larger, so the two lines are hard to read.

## Open questions (to settle in triage)

1. Is a general fix enough: one chart per entity type, or a way to pick which series to show? That helps every model, not only `random_need`.
2. Or a specific one: pair a property with a related property in the same chart? That needs the UI to know which properties belong together, which leans towards the economics. A general fix is more in keeping with an economy-agnostic tool.
3. Is this worth doing before Phase 3, or should it wait for the pattern-measurement work (assessment §6, item 3)?

## Acceptance criteria (draft)

- [ ] Running `varied-village.json`, a user can see mean `need` and mean `need_today` on one readable chart without other series swamping them.
- [ ] Nothing in the UI names `need` or `need_today` specifically.

## Progress
