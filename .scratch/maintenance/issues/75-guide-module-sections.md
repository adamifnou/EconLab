# 75: Guide sections for five modules

**Status:** resolved
**Level:** Light
**Blocked by:** none
**SRS:** none
**Test command:** none (documentation)

## Goal

Ticket 28 asked that every module be documented in `docs/creating-worlds.md` like the others. `double_auction`, `employment`, `payout`, `reservation_wage` and `vacancy_wage` have no section. Add one each, in the style of the existing module sections, from each module's `Description`.

## Acceptance criteria

- [x] Each of the five modules has a section with its parameters, the properties it needs, and a short example.
- [x] Every module in `catalogue()` now has a section.
- [x] Each section's parameters, refusals and order notes match the module's `Description` (for example `employment`'s conflicts and `reservation_wage`'s "list it after employment").

## Decisions

1. Raised by the reviewer's audit (2026-12-24), finding 3.
2. Triaged and approved by the economist on the user's delegation (2026-12-24).

## Progress

- Sections added for all ten modules without one: the five named, plus `job_search`, `inventory_pricing`, `mean_price`, `snapshot` and `planned_spending`, which criterion 2 also covers.
- Each section checked against the module's `Description` and install code; the per-agent settings list under "Modules" completed (`known`, `sample`, `raise_ppm`, `cut_ppm`).
- Escalation: the helper's draft had factual errors (`double_auction` cap range, missing run-stopping failures, `employment` `cut` values); `dev` audited and fixed all ten.
- Open question for the economist: `mean_price` requires the link type's `buyer` and `seller` to be optional and mutable, which its `Description` does not say. The guide documents what the code enforces.
