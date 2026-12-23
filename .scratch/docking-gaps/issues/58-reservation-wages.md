# 58: Reservation wages: cut after an unemployed period, raised to income

**Status:** resolved
**Level:** Standard
**Blocked by:** 56
**SRS:** 7.2, 7.3, 9.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Ticket 40 says the reservation wage "adapts" but gives no rule. Lengnick (p.109, fn 25): at the end of each month, a household whose labour income exceeds its reservation wage ω raises ω to that income. A household unemployed during the month cuts ω by 10%. People lower their demands after time out of work and anchor on what they last earned. The rule is human-like and imposes no aggregate outcome.

Build an opt-in rule, run at the end of the period:

- **Unemployed.** A worker with no employer on at least one working tick of the period (ticket 56's record): ω_new = ⌊ω · (100 − κ) / 100⌋, κ a whole-percent parameter. The floor is 1.
- **Employed.** If the period's labour income exceeds ω, set ω to that income. Otherwise leave ω unchanged.
- Income is what `employment` paid this period, read from the world.
- **Both.** A worker who was unemployed for part of the period and whose income still exceeds ω: the raise wins, since the household anchors on what it actually earned (fn 25).

## Acceptance criteria

- [x] ω = 100, κ = 10, unemployed all month: ω becomes 90, then 81. It never falls below 1.
- [x] ω = 50, paid 60: ω becomes 60. ω = 70, paid 60: ω stays 70.
- [x] A worker without an employer for 1 tick of the month and paid 40 with ω = 100 gets ω = 90. Paid 120 with ω = 100, it gets ω = 120.
- [x] Runs are deterministic, and checkpoint-then-resume matches an uninterrupted run.
- [x] Without the module, existing fixtures are unchanged. The description is complete.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 3 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

## Progress

- Module `reservation_wage` (parameters `worker`, `every`, `at`, `cut_pct`): a jobless worker's ω falls by κ each period (100 → 90 → 81).
- Floor of 1, raise to income, the raise winning over a part-month cut, determinism, checkpoint resume and install refusals: these tests passed on their first run, since the first GREEN built the whole rule. Each was checked by mutation: breaking the matching branch makes it fail.
- Review: no blocking findings. The non-blocking tidy-ups were done as a refactor, and the description now says `every` must match employment's pay period.
- Escalation: once, `dev` ran the formatter over a test file. You approved reverting it, and `qa` then made the formatting fix itself.
