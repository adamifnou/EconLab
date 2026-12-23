# 74: Wage raises survive employment's period cut

**Status:** needs-triage
**Level:** Critical (it sets wages)
**Blocked by:** none
**SRS:** 7.2, 9.3
**Test seams:** `vacancy_wage` and `employment` together through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

`employment` with `cut = "period"` (sensitivity run S4) restores each firm's `uncut_wage` on a period's first tick (`employment.rs:122-129`). `vacancy_wage` also runs in `planning` on that tick. If `vacancy_wage` comes first, `employment` overwrites the month's raise: a wage of 25 raised to 25.4 is put back to its uncut value. Ticket 56's decision 3 handed this to ticket 61, which missed it. Both audit reviewers found it (2026-12-24).

Also settle: `vacancy_wage` reads an omitted `at` as `start`, while ticket 54 made an omitted `at` mean `end` everywhere. Either require `at = "start"` explicitly or record why this module differs.

## Acceptance criteria

- [ ] With both modules and `cut = "period"`, a raise or cut made by `vacancy_wage` is never lost: either the order is enforced at install (a refusal names the order) or the modules compose in any order. A test shows each.
- [ ] The rule's description and `docs/docking/lengnick-2013.md` state the required order.
- [ ] The `at` default is settled and tested.
- [ ] Without `cut = "period"`, existing fixtures are unchanged.

## Decisions

1. Raised by the reviewer's and economist's audits (2026-12-24). The economist to choose the fix at triage.

## Progress
