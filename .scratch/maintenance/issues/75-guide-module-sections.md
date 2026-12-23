# 75: Guide sections for five modules

**Status:** ready-for-agent
**Level:** Light
**Blocked by:** none
**SRS:** none
**Test command:** none (documentation)

## Goal

Ticket 28 asked that every module be documented in `docs/creating-worlds.md` like the others. `double_auction`, `employment`, `payout`, `reservation_wage` and `vacancy_wage` have no section. Add one each, in the style of the existing module sections, from each module's `Description`.

## Acceptance criteria

- [ ] Each of the five modules has a section with its parameters, the properties it needs, and a short example.
- [ ] Every module in `catalogue()` now has a section.
- [ ] Each section's parameters, refusals and order notes match the module's `Description` (for example `employment`'s conflicts and `reservation_wage`'s "list it after employment").

## Decisions

1. Raised by the reviewer's audit (2026-12-24), finding 3.
2. Triaged and approved by the economist on the user's delegation (2026-12-24).

## Progress
