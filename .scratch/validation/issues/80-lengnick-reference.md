# 80: Lengnick clean-room reference

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 37
**SRS:** 17.1, 17.3
**Test seams:** `tools/docking/lengnick/reference.ts` and its vitest tests `reference.test.ts`
**Test command:** `npm run check`

## Goal

A clean-room TypeScript implementation of Lengnick (2013), written by a fresh `qa` from the protocol `docs/docking/lengnick-2013.md` and this ticket alone, as in ticket 36. It supplies ticket 81's distributional comparison. Split from ticket 43 (user, 2026-12-27).

## Acceptance criteria

- [ ] The record shows `qa` wrote it from the protocol and this ticket alone, without opening `crates/`, `ui/`, `docs/docking/lengnick-2013/` or other tickets.
- [ ] `simulate({ start: "ic1" | "ic2", seed, burnIn, months, params? })` returns one record per measured month with the series of protocol §7: unemployed households at month start and end, open vacancies after hiring, unweighted and sales-weighted price index, firm sizes, the share of firms whose price changed, relative unsatisfied demand, output, and money held by households and firms.
- [ ] Its own seeded generator, no dependencies. Whole-number arithmetic where §8 asks for it.
- [ ] Tests cover each rule of protocol §2 on a small world, and money conservation.
- [ ] Interpretations it had to choose beyond the protocol are listed in this ticket's Progress.

## Decisions

1. Split from ticket 43 by the user (2026-12-27).

## Progress

## Comments
