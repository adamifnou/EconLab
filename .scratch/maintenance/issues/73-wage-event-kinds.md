# 73: Wage modules declare their event kinds

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**SRS:** 16.5
**Test seams:** `Model::event_kinds()` and the guard in `crates/mechanisms/tests/event_kinds.rs`
**Test command:** `cargo test`

## Goal

Ticket 53 says every module declares the event kinds it records. `reservation_wage` (58) and `vacancy_wage` (61) record events but never call `setup.declare_events`, so an experiment flow with `"event": "vacancy_wage"` is refused as an unknown kind. The guard test missed it because it lists 13 modules by hand and skips `fiscal`, `employment`, `payout`, `reservation_wage` and `vacancy_wage`.

## Acceptance criteria

- [ ] `reservation_wage` and `vacancy_wage` declare the kinds they record; an experiment flow naming either is accepted.
- [ ] Every id in `catalogue()` has a case in the guard, and an id with no case fails the test, so `fiscal`, `employment`, `payout`, `reservation_wage` and `vacancy_wage` are all checked.
- [ ] The declared kinds equal the transaction names, `reservation_wage` (reservation_wage.rs:72) and `vacancy_wage` (vacancy_wage.rs:100).
- [ ] Existing fixtures are unchanged.

## Decisions

1. Raised by the reviewer's audit of resolved tickets (2026-12-24), finding 1 (blocking).
2. Triaged and approved by the economist on the user's delegation (2026-12-24). A loop over `catalogue()` cannot build a manifest per module, so a completeness check is the seam.

## Progress
- Both wage modules declare their kind; experiment flows on `vacancy_wage` and `reservation_wage` are accepted.
- The guard checks every catalogue id and fails on an id with no case; it fails on the original bug (verified by reverting the wage declarations).
