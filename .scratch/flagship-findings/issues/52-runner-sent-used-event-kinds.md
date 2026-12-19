# 52: The runner measures outflows and inputs, and checks event names

**Status:** needs-triage
**Level:** Critical
**Blocked by:** none
**SRS:** 4.6, 16.4, 17.1
**Test seams:** `Experiment::from_text` and `run_in_order` in `crates/experiment/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Raised in the review of ticket 48 (2026-12-19). None of these blocked it.

1. **`sent` flow** (economist). `transferred` counts by the receiver's type only. Nothing gives one type's outflow, so a type's stock cannot be reconciled with its flows (SRS 4.6). Example: a bakery holds 10 bread, makes 5 and sells 4, and the 4 shows only as household inflow. Add `sent`, counted by the sender's type.
2. **`used` flow** (economist). `made` counts transformation outputs only. Inputs used up appear in no flow. Example: flour falls from 20 to 12 when 8 becomes bread, and no flow shows the 8. Add `used` for transformation inputs.
3. **Event names are not checked** (reviewer). A misspelled `event` (`"consme"`) is accepted and records 0 for the whole run, which goes against "bad metrics are refused before any run". The manifest has no list of event kinds. A fix probably needs modules to declare the event kinds they record, which touches the model crate.

## Acceptance criteria

- [ ] `sent` and `used` each equal a hand table on a tiny fixture world.
- [ ] On a fixture, a type's stock change over a window equals its inflows minus its outflows.
- [ ] An unknown event name is refused before any run, if the event-kind declaration is agreed.

## Decisions

1. Drafted by the Master from the ticket 48 reviews (2026-12-19).
