# 82: planned_shopping, a goods market beside employment

**Status:** resolved
**Level:** Critical (money, transactions)
**Blocked by:** none
**SRS:** 3.2, 7.3, 9.2
**Test seams:** manifest install, then `step_days`, in a world with `planned_spending`, `planned_shopping`, `employment` and `recipe` (new test file `crates/mechanisms/tests/planned_shopping.rs`); install refusals for the conflicts
**Test command:** `cargo test`

## Goal

Ticket 43 cannot build the Lengnick manifest. Found at its delivery (2026-12-27):

1. `employment` (ticket 56: lasting jobs, monthly pay, emergency cut) and `adjusting_prices` (the only route to sequential daily shopping, ticket 63, and the monthly seller searches, 64 and 78) refuse each other (`employment.rs:18`, `adjusting_prices.rs:33`).
2. `adjusting_prices` also runs a daily labour market and reprices wages, and needs a `household_demand` provider. Requirements and conflicts are checked per module, before parameters matter (`crates/model/src/model.rs:55,60`), so no option can lift them.
3. Its market rewrites every seller's `price` each day (`market.rs:611-626`); with `price_change` = 0 the step is 0, so a monthly price rule survives only by accident.

Add a new module, `planned_shopping`, that reuses `market.rs`'s sequential shopping and seller search without a labour market. `adjusting_prices` and `employment`'s existing behaviour stay as they are.

## Acceptance criteria

- [x] `planned_shopping` requires only `money`, needs `visits`, `plan`, `plan_period` and `link`, and takes the search options of tickets 63, 64 and 78 (`known`, `stop_percent`, `price_search_ppm`, `switch_percent`, `quantity_search_ppm`, `search_weight`, `search_period`, `shortfall`, `shortfall_sum`, `requested`, `replacement`, `uniform_replacement`, `fallbacks`, `eat`).
- [x] It moves no labour, writes no `wage` and no `price`, and needs no `household_demand` provider.
- [x] It conflicts with `adjusting_prices`, `posted_prices` and `administrative_allocation`.
- [x] `employment` and `planned_shopping` install together.
- [x] `employment` and `random_need` refuse each other (`random_need` installs subsistence's `work` step, `subsistence.rs:141`, which would add labour a second time).
- [x] Worked example (economist): one household with money 300, a plan of 21 goods a month, employed at wage 30; one firm with stock 5 goods and price 10 a good, whose 1 worker makes 3 goods a day. After 21 days the firm's stock is 5 + 63 − 21 = 47, the household holds 300 − 210 + 30 = 120 and the firm has gained 180. Total money is unchanged.
- [x] The link top-up and the price and quantity searches are a separate daily process in phase `planning` (the searches on the first tick of `search_period` only); daily trade stays in `allocation`. A test shows a search on a month's first tick sees prices set earlier in that tick's planning phase (ticket 83, Decision 2).
- [x] Existing manifests run bit-identically (their tests unchanged).
- [x] The demand and consumption composition (Decision 2) is documented in `docs/creating-worlds.md`, and `plan_scale`'s wording there (line 323, "per good") says "per unit of the good resource".

## Decisions

1. Drafted by the Master at ticket 43's delivery (2026-12-27); the user chose a separate ticket and to park 43.
2. Triage by the economist on the user's delegation (2026-12-27). An option on `adjusting_prices` cannot work (item 2 of the Goal), so the fix is a new module. Demand and consumption for Lengnick: `planned_spending` (planning, `at` = start, every month) writes `plan`; `planned_shopping` turns it into daily purchases with `visits`, `plan_period` = month and `plan_scale` = 65,536 for milli-goods; `eat` = true, so households eat exactly what they buy, as `consume` events. No `random_need` or `subsistence`, no `need`, `need_today`, `wanted`, `urgent`, `unmet` or `hours` for demand, and no consumption phase. N7 unmet demand = plan / scale − consumed, from these records.
3. Order within a month (A10) is ticket 83; the search's own phase is in this ticket (economist's triage of 83, 2026-12-27). Plan scale and production order in the Lengnick manifest are ticket 43's.

## Progress

- [x] B1 Worked example: `planned_shopping` installs beside `employment` and `recipe`, reads but never writes `price`, no labour market (`Price::Read`, `install` with no `hire`).
- [x] B2 Conflicts with `adjusting_prices`, `posted_prices`, `administrative_allocation`; `employment` and `random_need` refuse each other.
- [x] B3 The link top-up and searches are `planned_shopping/search` in planning; trade stays in allocation; a search sees prices set earlier in planning, and a later planning module sees its result.
- [x] B4 Protection (passed at once): Decision 2 composition with `planned_spending` and `eat`; searches only on a month's first tick, daily top-up; install refusals.
- [x] Review fix: no `switch_ppm` switch step in `planned_shopping` without `price_search_ppm`; `switch_ppm`, `hiring`, `labour` refused.
- [x] VERIFY gap: the remaining search options (`search_weight`, `requested`, `replacement`, `uniform_replacement`, `fallbacks`) run under `planned_shopping`.

## Comments

The spike's generator is in `.scratch/validation/43-b2-attempt.patch` (apply to `tools/docking/lengnick/generate.ts` on branch `feature/43-lengnick-engine-inputs`). With `employment` dropped it installed and ran 63 ticks with money conserved, after adding a `consumption` phase, `random_need` as demand provider, household `wage` and firm `price` and `wage` with min 1. The economist found its `plan_scale` 1,000 times too large (65,536 × 1,000 where 65,536 is right for milli-goods).
