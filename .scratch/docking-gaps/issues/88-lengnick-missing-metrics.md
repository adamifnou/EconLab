# 88: Lengnick experiment files record cuts, money by type and idle firms

**Status:** needs-triage
**Level:** Standard (proposed)
**Blocked by:** 87 (its result may change what is worth recording)
**SRS:** 17.3
**Test seams:** the experiment files through `tools/docking/lengnick/generate.ts`, pinned by `every_protocol_6_2_label_has_a_seeded_experiment_file_that_runs_and_records_ticket_67_series` in `crates/experiment/tests/lengnick.rs`
**Test command:** `npm run check`

## Goal

Raised by the economist's audit (2026-12-27). The protocol asks for figures the experiment files do not record, so ticket 81 would have to run twice:

- §7.9 and A8 (fn 24): count and size of emergency wage cuts per run, so cuts of 5% or more and of 10% or more can be counted per cut and per firm-month. Count by size, not by number of cut events: some cuts go from 1 nano to 1 nano (ticket 80's VERIFY).
- §7.10 and P6's Δm: money held by households and by firms, as totals by type.
- N5: the number of firm-months with zero employees.

## Acceptance criteria

- [ ] Every 6.2 experiment file records the three, under names the test fixes.
- [ ] If the engine cannot express one of them (for example, no event or property carries a cut's size), the triage picks the route and this ticket includes it.
- [ ] Generated; ticket 43's experiment-file test checks the names and a short run.

## Comments
