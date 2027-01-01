# 123: Collateral: pledged capital limits lending and blocks sales

**Status:** needs-triage
**Level:** Critical (money, business liquidation)
**Blocked by:** 109
**SRS:** 4.5, 6.4, 6.5; ADR 0015
**Test seams:** to agree at triage

## Goal

A loan records `pledged` units of a named resource held by the debtor, and lending is limited by loan-to-value at the module's valuation rule. `business`'s liquidation refuses a sale that would take the debtor below its pledged total. This gives 110 its secured creditors.

Split from 109 on the economist's triage, decided by the user (2027-01-01).

## Open at triage

The replacement-cost valuation is 0 outside the labour phase in `growth_village` (44, decision 5), so pledged capital would be worth nothing when lending runs. Either lend in a phase where labour is held, or pick another valuation rule.

## Acceptance criteria

To write at triage. At least: 44's check holds every tick; AC-13; kernel unchanged.
