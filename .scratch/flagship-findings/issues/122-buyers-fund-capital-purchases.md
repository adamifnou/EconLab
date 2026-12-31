# 122: Businesses can fund the purchase of a closing business's capital

**Status:** needs-triage
**Level:** to set at triage
**Blocked by:** 46
**SRS:** 4.6, 6.5, 8.2, 8.5

## Goal

Ticket 46 lets a closing business sell its capital, but on the flagship it almost never finds a buyer: 1–7 sales a year, none in 12 of 24 seeds. `pay` hands the owner all money above tomorrow's wage fund every run, so no business holds spare cash when another closes (ticket 46, Decisions 4 and 5). The stranded capital of the flagship report §4.3 remains.

Candidate designs, for the economist to choose between:

- **Retained earnings:** `pay` hands out only part of the money above the wage fund, so businesses build up cash to invest.
- **Credit:** a buyer borrows to buy (SRS 6.5, debts).

Either is a design change, not parameter tuning.

## Acceptance criteria

- [ ] Re-register ticket 46's direction test here, with an outcome robust to path divergence (see 46, Decision 5), agreed before the first run.

## Decisions

1. Filed by the Master at the end of ticket 46 (2026-12-31), on the user's choice.
2. From the economist's review of 46: a buyer still holds no good after buying, so the next `hiring` adds the investment step again. Bought capital comes on top of building instead of replacing it, so a sold-out buyer invests about twice in that period. Keep this in mind when re-registering the direction test.
