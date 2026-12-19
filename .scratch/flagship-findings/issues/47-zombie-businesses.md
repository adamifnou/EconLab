# 47: A business that cannot afford one hour of labour closes

**Status:** needs-triage
**Level:** Standard
**Blocked by:** none
**SRS:** 8.5, 6.5, AC-19
**Test seams:** `business` through `step_days` in `crates/mechanisms/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

`business` closes only when its money falls below `close_below` (`business.rs:247`), but hiring needs money of at least one hour's wage. Between the two, a business neither hires nor closes. Under a minimum wage in the flagship model the only bakery held 8 money against a wage of 10 and kept hunger at 100% for over a year (report §4.5). Close a business that cannot pay for one hour at the lowest wage on offer for a set number of days in a row (the number is a parameter).

## Acceptance criteria

- [ ] A business that cannot afford one hour of labour for the set number of days closes, through the existing closing path.
- [ ] A business that can afford it, or recovers within the window, does not close.
- [ ] With the window at its "never" setting, `business` behaves exactly as today.
- [ ] Money and capital are conserved.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request. Level may rise to Critical at triage, since closing moves money and capital.

## Progress
