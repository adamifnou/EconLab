# 50: `varied-village` newcomers start with a realistic wage

**Status:** resolved
**Level:** Standard
**Blocked by:** 114, 115, 116 (all resolved)
**SRS:** 4.3, 8.5, 17.2
**Test seams:** `examples/varied-village.json` through `crates/bench/tests/varied_village.rs` (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

In `examples/varied-village.json`, every household created during a run asks a wage of 1: the property default is 1, an artefact (report §2.5, §7.5). Give the default a range like the starting one (the flagship model used wage 60–90), so newcomers look like the households already there. (The draft also covered bakery price 120–180; decision 7 dropped it.)

## Acceptance criteria

- [x] `household.wage` defaults to Between {60, 90}. The file is in canonical form, and the starting groups keep 75. `bakery.price` is unchanged (decision 7).
- [x] A 360-day run of the example, with ten persons about to turn 20 added in the test to starting households so that some leave home: every household created during the run starts within 60..=90. Its starting value is the `before` of its first change to `wage` that tick, or else its end-of-tick value. At least one is observed.
- [x] Changed fixtures (`tests/fixtures/varied-village-day-20.json`, experiment tests pinned on varied-village) are regenerated, with the reason recorded here. `docs/models/varied-village.md` is regenerated.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19).
   - The labour market serves the cheapest seller first (`market.rs:56-68`), so a newcomer asking 1 against 75 sells all its hours at 1/75 of the going rate.
   - A new bakery posting 1 sells below a unit labour cost of about 100 and climbs only about 1 a day. That manufactures early exits, which would impose the young-firm exit hazard ticket 42 pre-registers.
   - The ranges are centred on the starting values, ±20%, as in the flagship model.
   - Starting groups stay fixed because wage and price are state, not traits, and must stay out of the 30-year stationarity test.
   - Known limitation: the ranges lag a market that has drifted. In the deflated flagship, a newcomer asking 75 would sell nothing for about 76 days. Anchoring newcomers on the market is a later imitation behaviour (ticket 30, decision 4); tickets 39 and 41 should stop the collapse that makes it bite.

3. Paused by the user (2026-12-20) until 39 and 41 land. With the new ranges, seed 18 collapses to wage 1 by day 180, so `the_varied_village_runs_a_year_with_agents_that_differ` fails on "all wages equal". Seeds 1–6 collapse about as often with the old defaults (3 of 7 runs each way), so the cause is the known deflation fragility, not this change. Keep seed 18 and the test as they are.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). Blocked by 70 instead of 39 and 41: only 70 makes the villages spend from the plan.
5. Paused again by the user (2026-12-30). With 39, 41 and 70 resolved, the GREEN still makes seed 18 collapse to wage 1, and `the_varied_village_runs_a_year_with_agents_that_differ` fails on "all wages equal". Ticket 113 diagnoses the collapse first.
6. Ticket 113 found a model defect that ticket 50 does not cause. On the user's decision (2026-12-30), ticket 50 waits for 114 (spending from the plan) and 115 (step rounding). Decision 3 stands. After both, rebase the branch, rerun the year test, and regenerate the day-20 fixture.

7. Scope cut to the wage only by the user (2026-12-31). Since ticket 116, `examples/varied-village.json` sets `business.entry_price` to the founder's `mean_price`, so a founded bakery no longer opens at the `bakery.price` default. The old RED (5b12125) and GREEN (13bc220) were dropped, not rebased; the new RED is written fresh on `develop`.

## Progress

- Superseded by decision 7 (the two bullets below describe the dropped wage-and-price attempt). Branch `feature/50-varied-village-newcomer-defaults` held the RED test `households_and_bakeries_created_during_a_year_start_with_a_wage_and_price_like_the_others` (crates/bench/tests/varied_village.rs). GREEN only needs the two defaults in `examples/varied-village.json` (`docs/models/varied-village.md` does not change), followed by regenerating `tests/fixtures/varied-village-day-20.json`.
- 2026-12-30: branch rebased onto `develop` (RED 5b12125, still failing at day 6 on wage 1). GREEN 13bc220 sets the two defaults and regenerates `tests/fixtures/varied-village-day-20.json` (a bakery is founded and closed within 20 days). The newcomer test passes, but the year test fails (decision 5). `docs/models/varied-village.md` and the experiment tests are unchanged. The suite and review have not run. The branch is not pushed.
- Review (reviewer, 2026-12-31): no blocking findings. Ticket text brought in line with decision 7.
- 2026-12-31 (after decision 7): RED 5e3a5f6 `households_created_during_a_year_start_with_a_wage_like_the_others` failed at day 6 on wage 1. GREEN sets `household.wage` default to Between {60, 90}. The year test `the_varied_village_runs_a_year_with_agents_that_differ` now passes, and so does the full `cargo test`. `tests/fixtures/varied-village-day-20.json` was regenerated and is byte-identical, because no household is created in the first 20 days. `docs/models/varied-village.md` is unchanged (regenerated with `ECONLAB_WRITE_MODELS=1`). The experiment tests pinned on varied-village pass unchanged.
