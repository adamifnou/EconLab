# 77: Series read inside a period

**Status:** ready-for-agent
**Level:** Critical (the pre-registered statistics depend on these series)
**Blocked by:** 39, 40
**SRS:** 9.3
**Test seams:** `snapshot` through `step_days` in `crates/mechanisms/tests/`; the runner read in `crates/experiment/tests/`
**Test command:** `cargo test`

## Goal

Ticket 67 reads the world once per period. Protocol A7 needs vacancies V_t after the month's hiring decisions and before search, paired with unemployed U_t^start at that moment. P5 (share of firms changing price) needs the price at the start of the month. Either a module snapshots these into properties, or the runner reads at a named phase.

## Acceptance criteria

- [ ] V_t = Σ vacancies copied after the hire decision and before search; U_t^start = active workers with `employer` null at that moment. Example: 3 firms each open 1 vacancy and search fills 2. V_t = 3, but the month-end reading is 1.
- [ ] `price` is copied before 39 runs on the first tick, so P5 (N6) compares the month-end price with it.
- [ ] A test shows the values differ from the month-end reading when hiring happens.

## Decisions

1. Raised by the economist's audit (2026-12-24), finding 5. Kept apart from 67 so 67 is not reopened.
2. Triaged and approved by the economist on the user's delegation (2026-12-24). Use a generic `snapshot` module, not a runner hook: it copies a property of a type into another property on a period's first tick. It is neutral and survives a checkpoint, and 67 reads the copies at month end. Its place within `planning` follows manifest order, as set by 40's first-tick order. Blocked by 39 and 40; 62 adds nothing V_t needs.

## Progress
