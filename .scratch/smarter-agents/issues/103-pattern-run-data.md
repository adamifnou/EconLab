# 103: Runner data for the pattern report

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**Blocks:** 42, 104
**SRS:** 17.3, 17.1
**Test seams:** the experiment file and `run` in `crates/experiment/tests/`, plus the CLI where its output changes
**Test command:** `cargo test`

## Goal

Split from ticket 42 on the user's decision (2026-12-29). The measures in `docs/patterns/pre-registration.md` need run data that the runner cannot give yet. This ticket adds the smallest set, named by the economist. Every option is opt-in: an experiment file that does not use it gives byte-identical output.

## Acceptance criteria

- [ ] **Ids with values.** A `values` row also carries the entity ids, in an array parallel to the values and in the same order.
- [ ] **Gross increase per entity.** There is a way to report, for each kept entity, the sum of positive changes to one whole-number property over the row's window, with ids. This is the existing `increase` flow, kept per entity instead of summed. The tests show that it counts wages and dividends paid into `money`. It names no model property in code.
- [ ] **Per-metric interval.** A metric may set its own `every`, a multiple of the experiment's `every`. It is refused otherwise. Per-entity windows run over the metric's own interval.
- [ ] **Founded entity is visible.** A recorded `found` event lets a reader tell which entity was founded and when, and a `close` event tells which one closed. If either already holds, a test proves it.
- [ ] Existing fixtures and outputs are unchanged when none of these options is used.

## Decisions

1. Economist (on the user's delegation, 2026-12-29): smallest plumbing for the pre-registration. If the per-metric interval is too big a change, the fallback is to accept a large output file, never to run L twice.

## Progress

Design (Master, 2026-12-29), chosen so files that use none of it stay byte-identical:
- `"ids": true` on a `values` metric adds `"ids"` to its rows; `increases` rows always carry them, and `ids` is refused elsewhere.
- A new metric kind `increases: {entity_type, property}` takes a `where` and reports, per kept entity at the row's tick, the sum of positive writes over the window.
- A metric's own `every` must be a positive multiple of the experiment's.
- An event record gains `"status": [[entity, status], ...]` only when the event changed a status, so trade and cap records are unchanged.

- [x] Values rows carry ids with `"ids": true`.
- [x] `increases` reports each kept entity's gross raises with ids; counts wages and payouts, not net of tax.
- [x] A metric's own `every` sets its rows and its window.
- [x] A bad metric `every`, and `ids` off values and increases, are refused.
- [x] Event records list status changes, so `found` names the new entity as active and `close` the closed one as ended.
- [x] Review: `ids` refused on `increases`; protection tests for `flow` and summed `total` under their own `every`.

## Comments

**Master, 2026-12-29:** In `business`, `close` begins with the business as subject (`business.rs:412`). `found` begins with the founder as subject (`business.rs:334`), so the new bakery may appear only among the event's changes. Check this.

**Master, 2026-12-29:** Before ticket 42's run, check that nothing but wages and payout raises household money in Lengnick ic1, and that no mechanism writes money twice in one event. `increase` counts gross writes.
