# 46: A closing business sells its capital instead of losing it to the state

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none (47 and 48 resolved)
**SRS:** 4.6, 8.2, 8.5, 6.5, 17.2, AC-19
**Test seams:** `business` through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` on the flagship fixture (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

Today a closed bakery's capital goes to the state, which never uses it: by year 30, 91% of all capital in the flagship model is stranded (report §4.3). Instead, a closing business offers its capital to the other businesses at a price, and only what nobody buys goes to the state.

Design, settled:

- **Parameter.** `liquidation`: a percentage of replacement cost, 1–100. Default null means off, and capital goes to the recipient as today.
- **Price.** The reference wage w is the lowest `wage` among active `worker`s still holding labour at the run (as in ticket 47). Unit price p = max(1, floor(liquidation × labour_per_capital × w / 100)). Replacement cost is what `build` spends to make one unit. If no worker holds labour, nothing is sold.
- **Buyers.** Active producers that are not closing this run and hold none of the good, which is the signal on which `hiring` invests. Each wants max(1, floor(max(invest% × capacity, labour_per_capital) / labour_per_capital)) units and buys min(want, units left, floor(money / p)).
- **Order.** Closing businesses are taken in keyed random order. For each one, buyers are taken in keyed random order (stream `liquidation`, keyed by the closing business).
- **Proceeds** go to the heir, like the business's money. Unsold units go to the recipient.
- **Out of scope.** Newcomers are founded after closing, so they cannot buy. Selling the state's stranded stock is state behaviour, not this ticket. Once debts exist, creditors come first (SRS 6.5).

## Acceptance criteria

- [ ] Worked example: 10 units, w = 2, labour_per_capital 40, liquidation 30, so p = 24. Buyer A has money 100 and capacity 80 hours, so it wants 1 unit; buyer B has money 60 and capacity 400 hours, so it wants 2; invest is 25% for both. Drawn order A then B: A pays 24, B pays 48, the heir receives 72, and 7 units go to the recipient.
- [ ] Money and capital are conserved. No buyer's money goes below 0. Runs are deterministic, and checkpoint and resume match.
- [ ] With `liquidation` null, existing summary fixtures and `checkpoint_compat` are unchanged.
- [ ] A buyer holding unsold good buys nothing. Nothing is sold when no worker holds labour.
- [ ] Two identical buyers that sold out and could each buy everything: each comes first within its 99.9% binomial interval of 0.5 over 1,000 closures.
- [ ] ~~Direction test on the flagship fixture, seeds 1–24, 360 days, liquidation 30 against null. At day 360, capital held by `state` is lower in at least 19 of 24 seeds, and capital held by bakeries is higher in at least 19 of 24 (sign test, p = 0.0033).~~ Failed and replaced by Decision 5.
- [ ] Matched test (Decision 5): from flagship states where a business closes and a buyer has money above its wage fund, one run with liquidation sends fewer capital units to the state than the same run without.
- [ ] The description's constraints and randomness text are updated.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19).
   - Fire sales go to firms in the same industry at a discount, and fail when those firms are themselves constrained (Shleifer & Vishny 1992). In a slump with no sold-out firms, nothing sells, as the model implies.
   - A discount makes buying cheaper than building, so a sold-out firm prefers to buy.
   - Ramey & Shapiro (2001) find displaced capital sells far below replacement cost. 30 is a reasonable model value; tests may use any value.
3. Details fixed by the Master at delivery (2026-12-31):
   - With `liquidation` set, the run first decides who closes: idle businesses that reach `idle_days`, and businesses with money below `close_below`, both judged before any sale. Those are the closing businesses; a buyer that falls below `close_below` by buying closes next run at the earliest.
   - The reference wage w is read once, after idle counting and before any closure.
   - A buyer's want is fixed once per run, from its holdings before any sale, and is the total it buys that run from all closing businesses.
   - `liquidation` needs `worker` and `wage`, refused like `idle_days` without them. Sales are events of kind `liquidate`, declared only when `liquidation` is set.
   - With `liquidation` null, the run's code path is left exactly as it is today.
   - The direction test adds `worker` = household and `wage` = wage to the flagship override, and a metric for capital held by bakeries.
4. The pre-registered direction test first failed (state capital lower in 15/24 seeds, bakery capital higher in 14/24): buyers spent their wage fund on capital, then could not hire and closed, in cascades. Economist ruling (2026-12-31, on the user's delegation): a buyer spends only money above what tomorrow's hiring needs, as `pay` judges it: units ≤ floor(max(0, money − keep_per_hour × hiring) / p), with hiring taken before any sale. It spends only what `pay` would hand to the heir that run (Myers & Majluf 1984; Fazzari, Hubbard & Petersen 1988; Shleifer & Vishny 1992). The direction test is rerun unchanged; if it still fails, the user decides on a corrected criterion.
5. The rerun after Decision 4 failed worse: state capital lower in 7/24 seeds, bakery capital higher in 6/24. Sales happen in only 12 of 24 seeds, 1–7 a year against 9–39 closures; the other 12 runs are identical to off. Where sales happen, 1–3 of them send the run down a different path, so day-360 stocks are the wrong outcome for a per-seed sign test. Data: `.scratch/flagship-findings/data/46-direction-after-decision-4.txt`.
   - Finding (economist): with full payout and no credit, liquidation at 30% almost never finds a buyer, and the stranded capital of report §4.3 remains. It is the Shleifer & Vishny (1992) result, but here the buyers' lack of cash follows from the full-payout rule, an assumption. This ticket does not fix stranded capital.
   - The user chose (2026-12-31): record the failed criterion, replace it with a matched test of the mechanism, merge 46 as an opt-in mechanism, and file ticket 122 for buyer funding, where the direction test is re-registered.

## Progress

- [x] 1. `liquidation` parameter, 1–100, default null; needs `worker` and `wage`.
- [x] 2. Worked example: sale at 30% of replacement cost, proceeds to heir, rest to recipient.
- [x] 3. Who buys: not a buyer holding good, not a closing business; money cap; nothing sold with no worker holding labour; a buyer short after buying closes next run at the earliest.
- [x] 4. Fairness: two identical buyers each first within the 99.9% interval over 1,000 closures (passed on first run).
- [x] 5. Conservation, no negative money, determinism and checkpoint resume with liquidation set (passed on first run).
- [x] 6. Description: inputs, constraints, information, randomness, failure and rule name liquidation.
- [x] 7. Decision 4: buyers spend only money above their wage fund.
- [x] 8. Matched flagship test (Decision 5): identical until the first sale, then the state holds fewer units by exactly those sold; 12 of 24 seeds have a sale.
- [x] 9. Review: buyer order keyed by the seller alone; checked arithmetic; wage-fund wording; protection tests for next-run closing and totals across sellers.
