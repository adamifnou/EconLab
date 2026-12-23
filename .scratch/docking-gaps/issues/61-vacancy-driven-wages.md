# 61: Wages driven by vacancies

**Status:** resolved
**Level:** Critical (randomness, and it sets wages)
**Blocked by:** 55, 56 (62 is needed for the docking only)
**SRS:** 7.2, 9.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; a direction test through `crates/experiment`
**Test command:** `cargo test`

## Goal

Lengnick's firms raise their wage when they could not fill a position, and lower it after a long time fully staffed (eq 5, pp.106–107). The economist noted that his wages follow unfilled vacancies, not demand (ticket 39, comment of 2026-12-19). Ticket 39 covers prices and hiring only. The rule is local and human-like: a firm learns the going wage from its own failure to hire.

Build an opt-in rule, run at the start of the period:

- **Raise.** If a vacancy was open at the end of last period, w ← w + ⌊w · k / 10⁶⌋, with k drawn from 0 to δ_ppm (ticket 55).
- **Lower.** If no vacancy was open at the end of each of the last γ periods, w ← w − ⌊w · k / 10⁶⌋. The window slides, so the wage can fall every period while it holds (protocol N2). A firm property counts consecutive full periods.
- Raise takes precedence. The floor is 1.
- **Reset option** (sensitivity run S6): the full-period count resets to 0 after each cut, so the next cut needs γ more full periods.
- **Start.** The count starts at 0, so no cut happens before γ periods of history exist.
- It reads ticket 56's `vacancies`.

## Acceptance criteria

- [x] An unfilled vacancy raises the wage by a step in [0, δ]. γ = 3 full periods lower it in the 4th period and in each one after, until a vacancy opens.
- [x] A raise resets the full-period count. With the reset option, γ = 3 gives cuts in periods 4, 7, 10.
- [x] No cut happens in the first γ periods.
- [x] Direction test: a permanent rise in labour demand raises the mean wage against a paired baseline, with a one-sided paired test at p < 0.01 over 50 seeds.
- [x] The rule reads only the firm's own state. Runs are deterministic.
- [x] Without the rule, existing fixtures are unchanged. The description is complete.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 5 (2026-12-20), on the user's request. A separate ticket, because ticket 39 does not take wages.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

## Progress

- [x] 1. Raise: an open vacancy raises the wage by a step in [0, δ] from period 2; a firm without one stays put.
- [x] 2. Sliding cut: γ full periods cut the wage each period from period γ+1; a vacancy raises and restarts the count.
- [x] 3. Reset option (S6): with `reset`, γ = 3 cuts in periods 4, 7, 10 only.
- [x] 4. Floor 1, determinism, checkpoint resume and install refusals (passed at once; kept as protection).
- [x] 5. Direction test: more open vacancies raise the mean wage in 50/50 paired seeds (needs 33, p < 0.01). An equal-demand control (throwaway, not committed) gave 0/50; it only shows ties count against.
- [x] Review: reviewer and economist found nothing blocking. Fixed: unknown `at` refused; description states the zero start and the 0→1 floor; direction-test scope documented. The ordering note went to ticket 62. Fresh QA verify: 7 of 7 mutations caught.
