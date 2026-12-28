# 88: Lengnick experiment files record cuts, money by type and idle firms

**Status:** resolved
**Level:** Standard
**Blocked by:** none (87 needs these whatever its result; still second in the order)
**SRS:** 17.3
**Test seams:** `employment` through `crates/mechanisms/tests/` (the `cut_size` property); the experiment files through `tools/docking/lengnick/generate.ts`, pinned by `every_protocol_6_2_label_has_a_seeded_experiment_file_that_runs_and_records_ticket_67_series` in `crates/experiment/tests/lengnick.rs`
**Test command:** `npm run check`

## Goal

Raised by the economist's audit (2026-12-27). The protocol asks for figures the experiment files do not record, so ticket 81 would have to run twice:

- §7.9 and A8 (fn 24): count and size of emergency wage cuts per run, so cuts of 5% or more and of 10% or more can be counted per cut and per firm-month. Count by size, not by number of cut events: some cuts go from 1 nano to 1 nano (ticket 80's VERIFY).
- §7.10 and P6's Δm: money held by households and by firms, as totals by type.
- N5: the number of firm-months with zero employees.

## Acceptance criteria

- [x] Every 6.2 experiment file records the three, under names the test fixes.
- [x] If the engine cannot express one of them (for example, no event or property carries a cut's size), the triage picks the route and this ticket includes it.
- [x] Generated; ticket 43's experiment-file test checks the names and a short run.
- [x] `main/0`'s 120-month rows with the new keys removed still hash to the current fingerprint (`6f2c14cb…`, since ticket 91 `dc9011ad…`); then both fingerprint entries are updated (the 7,000-month run takes about 18 minutes: its own heavy slot).

## Comments

**Economist triage (2026-12-27, on the user's request):** Ready-for-agent, Standard; drop the blocker on 87 (87 needs these whatever its result) but keep it second. Expressible today: `money_households` and `money_firms` (`total` of money, `over: end`); `idle_firms` (count firm where `employees` at_most 0; the month-end row's `employees` comes from day 21's work step, the same value N5's draw weighs). Not expressible: cut size. The `wage_cut` event nets the changes (summed in `run.rs:264`), so it gives a delta without the old wage, and under S4 that delta is 0. Route: `employment` gets optional `cut_size` naming a whole-number firm property (`cut_ppm`); at each pay it writes ⌊(old − new)·10⁶/old⌋ to every active firm, new = max(1, ⌊old·held/bill⌋), computed before S4's undo, 0 if no cut. No draws, no money moved. Metrics: `wage_cuts`, `cuts_5pct` (count firm where `cut_ppm` at_least 50,000), `cuts_10pct` (at_least 100,000), and `wage` (distribution, as in 87). Test example: wage 60·10⁹ nanos, 10 full-month workers, bill 600·10⁹. Held 570·10⁹ gives 57·10⁹ and 50,000 ppm (counted at 5%, not at 10%); held 540·10⁹ gives 100,000 (both); held 599,999,999,999 gives 59,999,999,999 and 0 ppm; wage 1 with held 0 gives 1 → 1 and 0 ppm; a firm cut last month but not this month reads 0. Seams: `crates/mechanisms/tests/` (employment) and the ticket 43 test. `npm run check`.

## Progress

- `employment` `cut_size`: each pay writes the cut in ppm to every active firm (0 if none), before the period undo.
- `cut_size` refused at install unless it names a writable whole-number firm property.
- Every 6.2 experiment file records `money_households`, `money_firms`, `idle_firms`, `wage_cuts`, `cuts_5pct`, `cuts_10pct` and `wage`; ic1 and ic2 declare `wage_cut_ppm` and set `cut_size`.
- Fingerprint: main/0 rows without the seven new metrics still hash to the live entries (120: `dc9011ad…`, 7,000: `14ea87c3…`; ticket 91 had replaced the `6f2c14cb…` named above). New entries: 120 `4cd02b74…`, 7,000 `ac6bf064…`.
