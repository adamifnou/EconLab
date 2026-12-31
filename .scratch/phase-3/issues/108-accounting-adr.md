# 108: Phase 3 accounting and ownership ADR

**Status:** resolved
**Level:** Light (a document that needs the user's approval)
**Blocked by:** none
**Blocks:** 44, 109, 110
**SRS:** 6.1, 6.4, 6.5, 3.2, AC-03
**Test seams:** none

## Goal

Decide, in an ADR under `docs/adr/`, the instruments of Phase 3: where claims live, who may create or destroy money and how, and ownership and property rights (SRS Phase 3 lists them first, as collateral needs them). The kernel stays free of any mechanism (SRS 3.2).

**Needs the user:** approval of the ADR.

## Acceptance criteria

The ADR, under `docs/adr/`, decides each point below, weighing the options named:

- [x] **Where claims live.** (a) each claim an entity (creditor, debtor, principal, terms); (b) running totals per entity; (c) a ledger in a module outside the world. (a) fits ADR 0005; (b) cannot say who owes whom; (c) breaks ADR 0005. Any kernel addition, such as relationships, is generic (SRS 3.2).
- [x] **Outside money in the balance-sheet matrix.** Under `fixed_money` nobody owes the money (3 holders of 100: row +300, no -300), so 44's zero-sum rows fail. A liability of a named issuer, or an asset nobody owes, exempt from zero-sum rows.
- [x] **Who creates and destroys money, and how.** The money check is "total = issued - destroyed" over authorised issuers, or "deposits = bank assets - bank equity". A wage of 50 paid from bank equity creates 50 of deposits with no loan.
- [x] **Lending existing money versus creating it** (SRS 6.4). Lending: lender -1,000 money, +1,000 claim. Creating: bank +1,000 loan, +1,000 deposit liability; borrower +1,000 deposit, +1,000 debt; money supply +1,000, by an authorised mechanism only.
- [x] **Bank profit.** Interest of 50 paid from deposits removes 50 of money unless the bank pays out or spends its profit.
- [x] **Interest in whole numbers.** 100,000 at 500 bp a year, accrued daily and rounded down, pays 4,680 not 5,000 (-6.4%). Accrue per period or carry the remainder; fix the rounding direction and the rate's unit.
- [x] **Ownership and property rights** (SRS 4.5). Legal owner versus holder; the single `owner` reference or shares as claim entities; what can be collateral and how a lien is recorded.
- [x] **Valuing goods and capital** in i64, for equity and 110's balance-sheet insolvency: historical cost, replacement cost (as `business.rs`), or last market price.
- [x] **Insolvency (110).** Secured creditors from collateral, then unsecured pro rata, then the owner or heir. A write-off lowers the bank's equity, not deposits. Pro rata remainder independent of iteration order (100 among 3: 33/33/33 + 1 by largest remainder, seeded tie-break as `share.rs`).
- [x] **When the check runs.** Every transaction, on the entities touched (SRS 6.1), or the full matrix each tick (44); cost against `docs/benchmarks/before-44.md`.
- [x] **Model neutrality.** The kernel knows no bank, money or owner; models without these modules run unchanged (AC-13); `fixed_money` and `issued_money` keep working.
- [x] The user approves the ADR.

## Decisions

1. **The user (2026-12-29):** build before docking, so the ADR moves ahead of docking. This replaces the decision of 2026-12-23 to draft it after the docking.
2. **The user (2026-12-31):** one bank first; several banks, with reserves and settlement (SRS 6.3), come in a later ticket.
3. **The user (2026-12-31):** bank money sits alongside state-issued money from the first credit model (the hybrid regime, SRS 6.2 item 4), against the economist's default of bank money only. The ADR must settle how the two interact: whether state money is held as bank reserves or by households directly, and how both appear in the money check and the balance-sheet matrix.

4. **The user (2026-12-31):** approved ADR 0015 (`docs/adr/0015-claims-are-entities-and-issuers-create-money.md`).

## Comments

**Economist triage (2026-12-31, on the user's request):** Status ready-for-agent, Light, no blockers; 110 added to Blocks.

- **Claims:** compare claims as entities, running totals per entity, and a ledger outside the world. Entities fit ADR 0005; a ledger breaks it.
- **Outside money:** under `fixed_money` the money row is +300 with no -300, so 44's zero-sum rows need a named issuer or an exemption.
- **Money creation:** a check that only counts loans fails when the bank spends its equity. A wage of 50 paid from equity creates 50 of deposits.
- **Two kinds of loan:** lending existing money (44's 1,000 example) and creating a deposit (109). SRS 6.4 requires the model to tell them apart.
- **Interest:** 100,000 at 500 bp, rounded down daily, pays 4,680 a year, not 5,000. Fix how interest accrues and is rounded.
- **Bank profit:** interest of 50 destroys 50 of deposits unless the bank pays out or spends its profit.
- **Ownership:** legal owner versus holder, collateral and liens (SRS 4.5), one owner or shares.
- **Valuation:** the rule for valuing goods and capital in whole numbers, which 110 needs for balance-sheet insolvency.
- **Insolvency (110):** creditor priority, and pro rata shares with a seeded remainder (100 among 3 is 33/33/33 + 1).
- **When the check runs:** every transaction or the end of each tick, with the cost at 300,000 people.
- **Questions for the user:** one bank or several (default: one); bank money only, or alongside state money (default: bank money only in the first credit model, hybrid later).
