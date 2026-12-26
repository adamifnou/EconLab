# 78: Monthly seller search on the month's shortfall

**Status:** resolved
**Level:** Critical (randomness)
**Blocked by:** 64 (resolved)
**SRS:** 7.3, 9.2
**Test seams:** `adjusting_prices` (`find_sellers` and the market in `crates/mechanisms/src/market.rs`) through `step_days`, checkpoint save and resume, and install, in `crates/mechanisms/tests/quantity_search.rs`, `price_search.rs`, `adjusting_prices_checkpoints.rs` and `adjusting_prices_installing.rs`
**Test command:** `cargo test`

## Goal

Ticket 40's and 64's seller searches run every market tick, and quantity search reads the previous tick's shortfall. Lengnick rewires once a month (p.107), on whether the household was constrained last month. With a 21-day month, ψ = 0.25 per tick is far above the paper's rate, and a per-tick ψ of 1 − 0.75^(1/21) is not the same rule.

Add a search period (for example `search_period`, a calendar period; search runs on its first tick) and make quantity search weight sellers by the shortfall summed over the previous period.

## Notes

- Raised by the economist in the review of 64 (2026-12-24).
- The top-up of links to closed sellers may still need to run daily. Decide at triage.

## Acceptance criteria

- [x] With `search_period: month` (21 ticks), links change through price search, ticket 40's switch or quantity search only on ticks 1, 22, 43 and so on. On ticks 2–21 not one link moves, whatever the prices and shortfalls.
- [x] A household with sellers A and B: A falls short by 1 on every tick from 1 to 21 (sum 21), and B falls short by 7 on tick 10 only (sum 7). On tick 22 it picks A 21/28 = 3/4 of the time, within a binomial interval.
- [x] A shortfall on tick 21 alone counts in tick 22's search. A shortfall on tick 22 does not; it counts on tick 43. `shortfall_sum` is 0 just before tick 22's market.
- [x] Paper rate: with `quantity_search_ppm` 250,000 and households short at a seller every month, the share that drop a seller is 1/4 per month, not per day, within a binomial interval over at least 400 household-months.
- [x] A dead link reused by the daily top-up halfway through a period starts its `shortfall_sum` at 0, so the new seller is not blamed for what the closed seller fell short. The same holds for every link whose seller is rewritten.
- [x] Only links of active households add to the sum. A household's links are frozen while it is inactive, so their sums do not grow.
- [x] With `search_period: day`, links are the same on every tick as with no `search_period`, except for a household that was inactive on some tick since its last search: the searches in between reset its sum to 0 (Decision 7).
- [x] A checkpoint on tick 10, then resume, matches a run with no break, including the half-month `shortfall_sum` and the links on tick 22.
- [x] If the sum overflows, the run stops with an error, not a panic.
- [x] Install refuses `search_period` without `link`, or when it is not a unit or period of the calendar. It refuses `shortfall_sum` without `search_period` or `shortfall`, naming `shortfall`'s property, or if it is not a mutable required whole number of the link type. It refuses `quantity_search_ppm` together with `search_period` unless `shortfall_sum` is given.
- [x] With the new parameters left out, every existing fixture is unchanged.

## Progress

- [x] 1. `search_period`: the switch step, price search and quantity search run only on the first tick of each period; the top-up stays daily. (The two install refusals for `search_period` came in with this step; their tests, in step 9, are checked by mutation.)
- [x] 2. `shortfall_sum`: each tick's shortfall is added after the market (checked addition), and every sum is reset to 0 after the search on a search tick.
- [x] 3. With `shortfall_sum`, quantity search weights by the previous period's total (3/4 case); the paper rate of 1/4 per month is guarded.
- [x] 4. A dead link reused by the daily top-up starts its `shortfall_sum` at 0; search-tick rewrites are covered by the reset of every sum after the search.
- [x] 5. Links of inactive households keep their sums frozen (passed at once; kept as protection).
- [x] 6. `search_period: day` moves links exactly as no `search_period` (passed at once; kept as protection).
- [x] 7. A checkpoint on tick 10 resumes to the same sums and links through ticks 22 and 43 (passed at once; kept).
- [x] 8. An overflowing sum stops the run with an error (passed at once, as step 2 used checked addition; a wrapping-add mutation makes it fail).
- [x] 9. Install refuses `search_period` without `link` or outside the calendar, `shortfall_sum` without `search_period` or not a mutable required whole of the link type, and quantity search with `search_period` but no `shortfall_sum` (the first two by mutation).
- [x] Review round 1: Decision 7 (reset every sum, AC7 amended); refusals of `shortfall_sum` without `shortfall` or naming its property; protection tests for search-tick rewrites, quantity search on ticks 23–43 and Decision 7; link state set by a test module instead of patched checkpoints; description corrected.
- [x] Verified by a fresh `qa` (every criterion has a test); `npm run check` passes.

## Decisions

1. Triaged and approved by the economist on the user's delegation (2026-12-25). Level Critical: it changes when random draws are made and how often. Blocker 64 is resolved.
2. `search_period` (optional text, a unit or period of the calendar, null by default; needs `link`). If it is absent, search runs every tick the market runs, as now. If it is set, the step after the top-up (ticket 40's switch, or price search) and quantity search run only on the first tick of each period. Day 0 is tick 1, as with `plan_period`, so the ticks are 1, T+1, 2T+1 and so on. Lengnick searches at the start of the month (§2.2, A10). There is no `at` parameter. On tick 1 every sum is 0, so quantity search does nothing there.
3. The top-up of links to closed sellers still runs daily (approved by the economist on the user's delegation, 2026-12-25). It keeps each household at `known` sellers and is not a search behaviour the paper describes. Lengnick has no firm exit, so this does not affect the dock either way. If it ran monthly, households would lose sellers for up to 20 days, an assumption the paper does not make.
4. `shortfall_sum` (optional, a mutable required whole-number property of the link type). After each tick's market, the tick's `shortfall` is added to it, with checked addition, for links of active households. On a search tick, quantity search weights by the sum as it stands before trade, which covers exactly the previous period. Then every sum is reset to 0, and any link whose seller is rewritten is also reset to 0. Being a property, the sum is saved in checkpoints, as `sum` was in ticket 66 (approved by the economist on the user's delegation, 2026-12-25).
5. Over a period, "constrained" (N14) means some seller fell short at least once in that period (approved by the economist on the user's delegation, 2026-12-25).
6. Added to 43's blockers (economist, 2026-12-25): without a monthly cadence, rewiring happens about 21 times the paper's ψ = 0.25 per month (84 times with ticket 40's certain switch), which breaks P8c and the dock.
7. Every sum, inactive households' included, is reset at each search (economist on the user's delegation, 2026-12-26, on the reviewer's finding). The sum means "constrained in the previous period"; a household away for part of it was not constrained on those days. Resetting only active links would carry a pre-absence shortfall into a later search. So AC7 excepts households inactive since their last search, whose old path searched on a stale `shortfall`.
