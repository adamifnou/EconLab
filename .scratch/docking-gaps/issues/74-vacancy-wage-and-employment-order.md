# 74: Wage raises survive employment's period cut

**Status:** resolved
**Level:** Critical (it sets wages)
**Blocked by:** none
**SRS:** 7.2, 9.3
**Test seams:** `vacancy_wage` and `employment` together through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

`employment` with `cut = "period"` (sensitivity run S4) restores each firm's `uncut_wage` on a period's first tick (`employment.rs:122-129`). `vacancy_wage` also runs in `planning` on that tick. If `vacancy_wage` comes first, `employment` overwrites the month's raise: a wage of 25 raised to 25.4 is put back to its uncut value. Ticket 56's decision 3 handed this to ticket 61, which missed it. Both audit reviewers found it (2026-12-24).

Also settle: `vacancy_wage` reads an omitted `at` as `start`, while ticket 54 made an omitted `at` mean `end` everywhere. Either require `at = "start"` explicitly or record why this module differs.

## Acceptance criteria

- [x] Firm with wage 1000, 10 workers, money 8000, `cut = "period"`: each worker is paid 800 and `wage_cut` records 1000→800. Next month the firm has a vacancy and draws k = 19,000 ppm. Its wage is 1019 whichever module is listed first. (Today, with `vacancy_wage` first, it is 800→815, then restored to 1000, so the raise is lost.) A cut after γ full periods likewise starts from 1000, not 800.
- [x] `uncut_wage` is no longer required. The ticket-56 test at crates/mechanisms/tests/employment.rs:227 is replaced (qa).
- [x] The rule's description and `docs/docking/lengnick-2013.md` state the required order.
- [x] `vacancy_wage` refuses an omitted `at` and `at = "end"`, and the message names `start`. Existing `vacancy_wage` manifests gain `at = "start"`, and their results are unchanged. The module's `inputs` and `failure` text match.
- [x] Without `cut = "period"`, existing fixtures are unchanged.

## Decisions

1. Raised by the reviewer's and economist's audits (2026-12-24). The economist to choose the fix at triage.
2. Triaged and approved by the economist on the user's delegation (2026-12-24). **Fix:** the modules compose in any order. Enforcing employment-first would contradict ticket 40's first-tick order, which puts `vacancy_wage` before `employment` planning. With `cut = "period"`, `pay` pays the scaled dues and records `wage_cut` (old, new) but leaves `wage` unchanged, so nothing has to be restored and `uncut_wage` is no longer needed. The result is the same as now: a period-only cut was undone before any work the next period, so no pay ever used the cut wage. S4 (A8, "this month only") cuts only this month's pay.
3. Triaged and approved by the economist on the user's delegation (2026-12-24). **`at`:** require `at = "start"` explicitly and refuse null with "set at = start". Under ticket 54 an omitted `at` never means start anywhere.

## Progress
- With `cut = "period"`, `pay` pays the scaled dues and the `wage_cut` event sets `wage` to the cut value and back, so the event carries old→new and the wage is unchanged; the first-tick restore is gone. A raise after a cut gives 1019 in either module order.
- `employment` no longer requires `uncut_wage`; its `inputs` and `rule` say a period-only cut leaves the wage unchanged and that wage-setting modules may run before or after it.
- `vacancy_wage` refuses an omitted, null or `end` `at` with "set at = start"; fixtures set `at = "start"`. Its descriptions and `docs/docking/lengnick-2013.md` (A8, S4) state that the modules compose in either order.
- Review notes (non-blocking): the `wage_cut` event's first wage change is the cut; analyses must read that one, not net the event. `payout` in settlement now reads the uncut wage after a period-only cut; the firm then holds only a rounding remainder, so the effect is below one money unit per worker.
