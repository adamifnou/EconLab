# 29: See average daily need next to average need in a run

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**SRS:** 2.2 (explicit assumptions), 16 (observability)
**Test seams:** `ui/src/lib/series.ts` (visible series and y-range) in Vitest; `tests/browser/run.spec.js` running `examples/varied-village.json` in Playwright.
**Test command:** `npm run test:ui`, then `npm run test:browser`

## Goal

`random_need` floors a day's need at 0, so when `variation` is larger than `need`, average need rises above `need` (need 1, variation 3 averages about 1.43). The economist recommended keeping that rule but making its effect visible: chart mean `need_today` next to mean `need`, so a user sees the gap instead of mistaking it for "uncertainty raises demand". Source: `docs/research/2026-12-18-econlab-assessment.md`, appendix, recommendation 2.

## What exists already

The Run view (`ui/src/Run.svelte`) has a sum/mean switch and charts every property's mean in one "Properties" chart. With "mean" chosen, household `need` and `need_today` already appear, but in the same chart as prices, wages and money, whose scales are hundreds of times larger, so the two lines are hard to read.

## Decisions

Triage by the economist on the user's delegation (2026-12-18):

1. A general series picker whose y-axis refits to the shown series. One chart per entity type is not enough: a household's own `money` and `wage` would still swamp `need`.
2. No pairing of related properties: knowing which properties belong together is economics, and the UI must stay neutral.
3. Not a prerequisite for anything; low priority, deliver whenever convenient. The guide already carries the warning; this adds the visible half.

## Acceptance criteria

- [ ] In the Run view a user can show or hide each series, and the y-axis fits only the shown series.
- [ ] Running `varied-village.json` with "mean" chosen and only household `need` and `need_today` shown, both lines are readable on their own scale.
- [ ] By default every series shows, as today.
- [ ] Nothing in the UI names `need`, `need_today` or any other model property.

## Progress

- [x] `yRange` in `ui/src/lib/series.ts` spans only the shown series (Vitest).
- [x] Run view: a checkbox per series in every chart, all shown by default; the y-axis and a "y from … to …" caption fit only the shown series (Playwright, varied-village).
