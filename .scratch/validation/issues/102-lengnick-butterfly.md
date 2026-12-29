# 102: Lengnick butterfly-effect run

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 99 (records it in the deviation log); its full run is scheduled with 101, after the EconLab build (user, 2026-12-29)
**Blocks:** 81
**SRS:** 17.1, 17.3
**Test seams:** to be agreed at triage
**Test command:** `npm run check`

## Goal

Raised by the user (2026-12-29) while delivering ticket 99, rather than recording the run as "not run". Protocol §7.10 (pp.114–116, Figs 10–12, fn 37): a 5% cut in one household's demand on one day; report the mean absolute output difference after 120 years against the benchmark. Not graded. No experiment file exists, and the engine probably has no way to make a one-day demand shock to one household.

## Acceptance criteria (draft, for triage)

- [ ] A one-day, one-household demand shock, as an option the manifest names, with no kernel change that depends on the mechanism (SRS 3.2). Tested: on the shock day only that household's planned demand falls by 5% (rounding stated); before it, the shocked and benchmark runs are bit-identical.
- [ ] The generator writes the butterfly experiment file (benchmark and shocked copy under the same seed), its size and runtime stated.
- [ ] Its statistic (mean absolute output difference after 120 years, fn 37) is computed by ticket 100's `compare.ts` or added to it.
- [ ] Runs that take two hours or more wait for the full runs after the build (ticket 101).

## Progress

## Comments
