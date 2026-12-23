# Ticket 56 working plan (Master) — shared contract for qa and dev

Module id `employment`, in `crates/mechanisms/src/employment.rs`, added to `catalogue()`.
Tests: `crates/mechanisms/tests/employment.rs` (+ helpers in `tests/common/employment.rs`).

## Parameters
- `worker`, `firm` (entity types), `labour` (resource), `money` (whole-number property on both types), `every` (calendar period, e.g. a 21-day `month`)
- `cut`: optional text. null or `"lasting"` = cut wage lasts (default, A8); `"period"` = cut holds for this period only (S4).
- `conflicts`: `posted_prices`, `adjusting_prices`, `subsistence` (static; model's existing conflict error names both modules).

## Properties (the shared contract)
Worker: `employer` (optional Reference; Null = none), `hours` (whole), `worked` (whole; ticks linked so far this period), `income` (whole; wage paid at the last period end), `jobless` (boolean; true if no employer on at least one tick of the current period).
Firm: money property, `wage` (whole), `employees` (whole; kept = linked workers), `vacancies` (whole; only checked to exist), `uncut_wage` (whole; required and writable only when `cut` = `"period"`; 0 = no cut pending, else the wage before the cut, stored by the `wage_cut` transaction and restored then reset to 0 at the next period's first tick).

## Timing
- Daily process in phase `planning`: on a period's first tick reset `worked`=0, `jobless`=false (and with `cut`="period" for each firm with `uncut_wage` > 0 restore `wage` from it and set it to 0). Cut links to anything not an active entity of the firm type. Each employed worker: `worked`+=1, deliver `hours` of labour to the employer by transfer (created on the worker, moved to the firm, or created on the firm — net: firm's labour rises by hours). Unemployed worker: `jobless`=true. Set each firm's `employees`.
- Period-end process (offset 0, `every`) in phase `settlement`: each firm pays each linked worker ⌊wage·worked/ticks in period⌋; sets worker `income`. Can't pay (money < wage bill for full-period-equivalent): pays ⌊m/l⌋ each, `wage` := max(that,1), event carrying old and new wage.
- Simplification: a worker switching employer mid-period is paid by its period-end employer for all ticks it was linked.

## Behaviours (one test each, in order)
1. Employed worker's `hours` of labour reach the employer each tick; an unemployed worker supplies none.
2. Two workers, wage 60, 21-tick month: each gets 60 on tick 21 only; unemployed gets nothing; `income` = 60, `jobless` false/true.
3. Linked 7 of 21 ticks at wage 60 gets 20.
4. Can't pay: money 50, 2 workers, wage 60 → 25 each, wage 25, cut event with old 60/new 25. Money 1 → 0 each, wage 1.
5. `cut`="period": wage returns to 60 on the next period's first tick.
6. `employees` equals linked workers.
7. A link to a closed firm (or non-firm) is cut on the next tick.
8. Loading with `posted_prices` is refused naming both modules.
9. Money and labour conserved; deterministic; checkpoint mid-month then resume = uninterrupted run.
10. Description complete (rule, information, constraints) — existing description tests cover catalogue entries.
