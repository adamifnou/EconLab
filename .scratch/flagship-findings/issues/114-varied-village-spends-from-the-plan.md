# 114: `varied-village` spends from the plan

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 116
**SRS:** 4.3, 8.5, 17.2
**Test seams:** `examples/varied-village.json` through `crates/bench/tests/varied_village.rs`, plus a 20-seed count (economist, 2026-12-30)
**Test command:** `cargo test`

## Goal

Ticket 70 lets households spend from a plan, but `examples/varied-village.json` never turns it on. Households there still buy only need plus reserve (`crates/mechanisms/src/subsistence.rs:172`). A worker earns about 600 a day and spends about 450, so money drains from bakeries into households. On seed 18, bakery money falls from 441,760 to 9,515. Wages then collapse (ticket 113).

Switch the example to `planned_spending`, with `random_need` reading the `plan` and a reserve of 0. Also turn on `entry_price` = `mean_price` (ticket 116) and `idle_days` 30. Set household starting money from the model, not by tuning:

- The plan buys z^0.9 loaves a month, where z = money / price.
- At founding, capacity is 75 × 10 × 8 = 6,000 hours a day = 3,000 loaves, which is 3 per household and equals need.
- So a household needs M with (M/P0)^0.9 = 30 × 3 = 90. At P0 = 150, M = 150 × 90^(1/0.9) ≈ 22,257.
- For comparison, 5,000 implies P* ≈ 27 (deflation and wage collapse). 30,640 assumes full-time output (4 loaves a day), which the economy cannot make at founding.

## Acceptance criteria

- [ ] The example uses `planned_spending` with alpha 9/10, `random_need` reads the plan with a reserve of 0, `entry_price` = `mean_price`, and `idle_days` = 30. `idle_days` also needs `worker`, `wage` and an `idle` property on the bakery type. Household starting money is 22,257 or its rounding. The formula and its assumed output are recorded in this ticket and in `docs/models/varied-village.md`. The file is in canonical form.
- [ ] Money and goods are conserved over a year's run.
- [ ] Seeds 1–20, one year: no run stops with an error. (With 5,000 money, 3 of 20 runs stopped. With 30.6k money and no entry price, 5 of 20 stopped.)
- [ ] Seeds 1–20, one year: fewer than 2 runs end with one distinct wage or a median wage of 5 or less. (Ticket 113's threshold. Variant G22 had a lowest median wage of 34. An entry price of 600 failed it on 13 of 20 seeds.)
- [ ] Seeds 1–20, on day 361 (the first tick of month 13, after `mean_price` updates): the median `mean_price` of households whose `mean_price` is above 0 is within ½ to 2× the median price of the bakeries with a sell event that day. (This catches an expectation error, in either direction, before it becomes a collapse. The width is a judgement. The measuring code has its own unit test.)
- [ ] A report, not a test: the year's total `unpriced`, the unmet need of households in their first month, and the 10th and 90th percentiles of household `mean_price` on day 361. Report material numbers to the economist for ticket 121.
- [ ] Changed fixtures (`tests/fixtures/varied-village-day-20.json`, experiment tests pinned on varied-village) are regenerated, with the reason recorded here. `docs/models/varied-village.md` is regenerated.

## Decisions

1. Raised from ticket 113's triage by the economist (2026-12-30); approved by the user.
2. The 20-seed count is heavy: run it alone (CLAUDE.md, Machine load).
3. First delivery stopped (2026-12-30). With the plan on and 5,000 starting money, the 30-year test stopped at tick 1351 ("a household's money buys more than 2^20 goods"). Founded bakeries opened at price 1 and dragged the unweighted `mean_price` down to 2–4. Two economists then debated the fix twice each way. The user approved the resulting plan: ticket 116 first, then this ticket revised as above. 117 is deferred, 118 does not block, and 119, 120 and 121 are follow-ups.
4. The exact agreed setup (entry price from `mean_price`, money 22,257) is untested until 116 lands. The nearest run is G22, with the entry price fixed at 150: 0 errors and median wages of 34–112 on seeds 1–20. If the 20-seed count fails, stop and report back.
5. No 30-year criterion until ticket 119 is done: the state leak drains 6–56% of money by year 30.
6. Dropped: "money ×100" (not neutral unless every nominal parameter scales with it) and "more than one bakery on 18 of 20 seeds" (trivially met with founding on).
7. Starting money in the example: M = 150 × 90^(1/0.9) ≈ 22,257, assuming founding output of 3 loaves per household a day (equal to need) and P0 = 150. The formula is in the manifest's `purpose` and so in the generated `docs/models/varied-village.md`.
8. Review (2026-12-31). The day-361 market price is each selling bakery's `price` at the end of the day, after `adjusting_prices` has moved it 1–10%. That is accepted: the closest seed is at 1.30, far from the band's edge. `reserve_own` is still drawn but no longer read (reserve 0); it is kept so the example's random draws, and so the fixtures, stay as they are. Removing it is a follow-up.
9. For ticket 121 (economist, 2026-12-31): about 0.311 of the 0.343 loaves of first-month unmet need a day is built into the plan, since a household buys exactly 3 whatever the day's swing; real shortage is about 1% of need. Report unmet net of that baseline, and month-by-month median price and unmet need for months 1–12, because demand is fixed in loaves within a month. `unpriced` = 0 and one shared `mean_price` per seed are built into full information, so they say nothing until `link` is used. Report issuance after tick 0, not raw `issued` (starting money is booked as issued).
10. For ticket 118: with 22,257 every household passes the 750 stake, so founding runs at about 1 a day (100 in 100,000 × 1,000 households): 10 bakeries become 30 by day 20. Founding is gated by money, not profit.

## Progress

- Branch `feature/114-varied-village-plan-spending` had one RED commit (4e4b50d, 333ee36 after the rebase): `households_spend_from_a_plan_with_no_reserve`, since renamed `households_spend_from_a_plan_and_bakeries_open_at_the_market_price_and_close_when_idle` in `crates/bench/tests/varied_village.rs`. It checks the plan switch and the reserve of 0, not yet `entry_price`, `idle_days` or the starting money. The developer's uncommitted change to the example was discarded. Rebase the branch on develop after 116 merges.
- Behaviour 1 done: the example uses the agreed setup (plan, reserve 0, alpha 9/10, `entry_price` = `mean_price`, `idle_days` 30, household money 22,257). It also installs `mean_price` (monthly, at start, every bakery's price), so `Information` is no longer listed as absent. Fixtures regenerated because the example changed: `tests/fixtures/varied-village-day-20.json` (day 20 now has 30 bakeries, not 8) and the module list in `crates/experiment/tests/run.rs`. `docs/models/varied-village.md` regenerated.
- Behaviour 2 done: a year's run conserves money (household, bakery and state money change only by the bank's issued less destroyed) and goods (stock checks and held stock equal to flows). The test passed at once and is kept as protection.
- Behaviour 3 done: `econlab_bench::expectation_in_band` measures the day-361 criterion, with its own unit test.
- Behaviour 4 done: the 20-seed test (`twenty_seeds_run_a_year_with_varied_wages_and_expectations_in_the_market_band`) passed at once. Seeds 1–20: no errors, 0 wage collapses (day-360 median wage 69–141, 15–89 distinct wages), every seed in the day-361 band (expectation median 176–322 against market median 159–303; seed 6 is 322 against 247, seed 18 is 217 against 303).
- Report for ticket 121: the year's total `unpriced` is 0 on every seed. Unmet need of households in their first month (the first 30 days, all present at start; the household count stays 1,000) is 205,791 over 20 seeds, about 10,300 a seed, or 0.34 loaves a household a day against need about 3. Day-361 household `mean_price`: p10 182 and p90 231 pooled over seeds; within a seed every household holds the same value, because `mean_price` sees every bakery.
- Review round 1: the starting-money formula now sits in the manifest's `purpose`, so it reaches `docs/models/varied-village.md`. The config test also pins the plan period and scale. `econlab_bench::lower_middle` replaces three copies of the median. The 20-seed test's report-only code was removed after the report was recorded (ee2efd7 has it).
