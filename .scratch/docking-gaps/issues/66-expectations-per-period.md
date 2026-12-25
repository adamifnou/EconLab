# 66: Expectations observe a period total

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 54
**SRS:** 7.3, 12.1
**Test seams:** `adaptive_expectations` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's firms set hiring and prices from last month's demand, d_old (eqs 6–7, p.107; protocol A2). Ticket 39 reads it through `adaptive_expectations` (ticket 38) with speed 100%. That module updates every day (`adaptive_expectations.rs:65`), from one observed value. It cannot form a monthly figure. Ticket 54 adds `at` only to modules that already take `every`. The protocol marks this "Check" (§5), and no ticket covers it. Found by the economist's ordering review (2026-12-20).

Give `adaptive_expectations` an optional `every` and `at`, as in ticket 54. Add an optional accumulating mode: the observed property is summed each tick into a named property (`sum`), so a checkpoint keeps it. The expectation updates once per period from the sum, and the sum resets. The default stays daily and unchanged.

## Acceptance criteria

- [ ] With `every: month` (21 ticks), speed 100% and the sum option, observed values of 2 per day give an expectation of 42 on tick 21, unchanged on ticks 22–41.
- [ ] Speed 50% from 0 gives 21 after the first month.
- [ ] With `at: start`, the update on tick 22 uses exactly ticks 1–21.
- [ ] If the sum overflows, the run stops with an error, not a panic.
- [ ] Omitting the new parameters leaves every existing fixture unchanged.
- [ ] Checkpoint mid-period, then resume, matches an uninterrupted run, including the partial sum.

## Decisions

1. Drafted by the Master from the economist's ordering review (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20). It does not block 39, whose general rule works without it. 43 lists it.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). Which of 63 and 66 supplies d_old to 39 is for the economist to rule before 63 starts.
4. Ruled by the economist (2026-12-24): 66 supplies d_old to 39, from 63's per-tick property (A2) or from sales (S1). It runs in `information`, before 39's `planning`, so tick 22 uses ticks 1–21.
5. Master's design (2026-12-25): `every`, `at` and `sum` are optional; without `sum` the update reads `observed` once a period. With `at: start`, tick 1 of a run has no finished period, so it never updates, with or without `sum` (other modules do run on tick 1 at `start`). The daily sum logs as its own event kind, `add observation`.

## Progress
- [x] Monthly update from the period's sum (every, at, sum parameters); tick 21 = 42, unchanged 22–41.
- [x] Speed 50% gives 21 after the first month.
- [x] `at: start`: tick 1 unchanged; tick 22 uses exactly ticks 1–21.
- [x] Overflow stops with an error; mid-month checkpoint resumes exactly (both `at`).
- [x] Review: sum reset, `every` without `sum`, install refusals tested; the add logs as "add observation" and exists only with `sum`.
