# 77: Series read inside a period

**Status:** needs-triage
**Level:** Critical (the pre-registered statistics depend on these series)
**Blocked by:** 40, 62
**SRS:** 9.3
**Test seams:** the experiment runner in `crates/experiment/tests/`
**Test command:** `cargo test`

## Goal

Ticket 67 reads the world once per period. Protocol A7 needs vacancies V_t after the month's hiring decisions and before search, paired with unemployed U_t^start at that moment. P5 (share of firms changing price) needs the price at the start of the month. Either a module snapshots these into properties, or the runner reads at a named phase.

## Acceptance criteria

- [ ] V_t and U_t^start are read after hiring decisions and before search, on the month's first tick.
- [ ] The start-of-month price is available for P5.
- [ ] A test shows the values differ from the month-end reading when hiring happens.

## Decisions

1. Raised by the economist's audit (2026-12-24), finding 5. Kept apart from 67 so 67 is not reopened.

## Progress
