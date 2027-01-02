# Claims are entities, and only named issuers create money

This ADR settles Phase 3's instruments before tickets 44, 109 and 110 are built. It covers ticket 108 and SRS 6.1, 6.4, 6.5, 4.5 and 3.2. The user chose one bank first, with the hybrid regime (2026-12-31). Households and firms keep one payment property, `money`. With the bank loaded, a non-bank's `money` is its deposit at that bank. Only named issuers create money, and every claim is an entity.

## Claims live in the world as entities

Each claim is an entity of a type the credit module declares. Its references are `creditor` and `debtor`. Its whole-number properties are `principal`, `rate_bp`, `accrued_since` (a tick), `remainder`, `arrears` and, optionally, `pledged` (units of a named resource held by the debtor).

The claim's one `principal` is the creditor's asset and the debtor's liability. So a claim balances by construction. A claim ends only when principal and arrears are 0, or when its creditor writes it off in a recorded transaction.

The kernel learns nothing new. References, entity types and invariants already exist. If finding a debtor's claims by scanning proves slow, the allowed addition is a generic reverse-reference index in the kernel. It goes in its own ticket, with benchmark evidence (SRS 3.2).

Rejected:

- Running totals per entity. They cannot say who owes whom, so there is no priority or write-off per creditor.
- A ledger inside a module. It breaks ADR 0005: state would sit outside the world, unseen by checkpoints and events.

## Money in the hybrid regime

Households and firms hold one payment property, `money`, as now. Every existing module that pays keeps working.

With the bank module loaded, a non-bank's `money` is its deposit at the one bank. The bank holds no `money`. State money (`issued_money`) is held only by the bank, as reserves. Households hold no cash.

With one bank, every unit of state money ever issued sits at that bank. So reserves equal the state issuer's issued minus destroyed. Reserves are derived, never stored. Several banks, a later ticket (SRS 6.3), turn reserves into a per-bank property moved by settlement.

Example: the state issues 100 to households. Their deposits rise by 100. The bank's reserves rise by 100, derived. The state issuer's `issued` rises by 100.

Rejected:

- Households holding state cash and deposits side by side. That gives two payment properties, and every paying module would have to choose which to pay with.

## Outside money in the balance-sheet matrix

Under `issued_money` and the bank, money is a liability of a named issuer. The state issuer's column holds -(issued - destroyed) on the reserves row, or on the `money` row when there is no bank. So the rows sum to 0.

Under `fixed_money` there is no issuer. Its `money` row is an outside asset that nobody owes. It is exempt from the zero-sum rule. Instead it is checked to equal the fixed supply, by `fixed_money`'s own check.

Example: 3 holders of 100 give a row of +300. The net worth of the economy includes the 300.

Real assets, goods and capital, form a second exempt row with no counterpart. This follows Godley and Lavoie (2007) on tangible capital.

Rejected:

- Requiring an issuer under `fixed_money`. That would change every `fixed_money` model.

## Who creates and destroys money

Every institution that may create money carries two running totals, `issued` and `destroyed`. This is the convention `issued_money` already uses, and it is a shared property name under ADR 0005.

There is one money check, run per transaction. The change in the sum of `money` over holders must equal the change in the sum of (issued - destroyed) over every entity carrying the totals.

`issued_money`'s invariant becomes this sum over all issuers. With one issuer it is identical to today, so models without a bank do not move.

The bank counts as issuing every payment it makes to a non-bank. That covers loans, wages, dividends and interest on deposits. It counts as destroying every payment it receives. That covers repayments, interest and fees.

Example: a wage of 50 paid from bank equity. The worker's deposit rises by 50. The bank's `issued` rises by 50, so the check passes. The bank's equity falls by 50, which 44's balance sheet sees.

"Deposits equal bank assets minus bank equity", where assets are reserves plus loans, is then an identity that 44's matrix checks. It is not a second money rule.

The bank's payments go only through the bank module in the first credit model. The bank is no market participant.

Rejected:

- A check that counts only loans. It fails as soon as the bank spends equity.

## Lending existing money and creating money (SRS 6.4)

There are two mechanisms.

Lending existing money creates a claim. The lender's `money` falls by 1,000 and the borrower's rises by 1,000. No totals change. This works under `fixed_money` too, because claims are not negative money, which `fixed_money` still forbids.

Creating money belongs only to the bank module. Example of a loan of 1,000: the claim has creditor bank and `principal` 1,000. That is the bank's loan asset and the borrower's debt. The borrower's deposit rises by 1,000, which is the bank's deposit liability. The bank's `issued` rises by 1,000, so the money supply rises by 1,000.

Repayment of x: the borrower's `money` falls by x, `principal` falls by x, and the bank's `destroyed` rises by x.

The bank's loans are the sum of `principal` over the claims it holds. This is derived, not stored.

The bank module conflicts with `fixed_money`.

## Bank profit

Example: interest of 50 is paid from deposits. The borrower's `money` falls by 50. The bank's `destroyed` rises by 50. The bank's equity rises by 50. The money supply falls by 50.

So the bank pays out its profit. At each period end it pays its equity above its required capital, set by a capital requirement parameter (SRS 6.4), as a dividend to its owner. That dividend issues deposits again.

With payout disabled, the drain is real and documented. It is not a bug.

Amendment (the user, 2027-01-01, ticket 109): the required capital for the dividend is the larger of a `minimum_capital` parameter and the capital requirement on loans. Without this floor a bank with no loans pays out all its equity and can never lend again. Real banks have a licensing minimum (EU CRD Art. 12). Lending is capped by the capital requirement alone.

## Interest in whole numbers

The rate unit is basis points per year, as a whole number.

The year length in ticks is a parameter of the credit module. It is 360 days in `growth_village`, and other models differ. It has no default.

Accrual is lazy and exact. Before any change to `principal`, and at each interest payment, interest since `accrued_since` is computed as follows:

(principal x rate_bp x ticks + remainder) / (10,000 x year)

The result is rounded down. The arithmetic runs in i128 and is checked back into i64. The remainder is carried in `remainder`, in units of 1/(10,000 x year) of money.

Rounding goes down, in the debtor's favour, and nothing is lost. Example: 100,000 at 500 bp over 360 ticks pays exactly 5,000, not 4,680.

Interest is simple, on principal only. Unpaid interest goes to `arrears`. Whether arrears bear penalty interest is for ticket 110 to decide.

Rejected:

- Rounding each tick down without carrying. At these numbers it loses 6.4%.
- Accruing every tick. It gives the same result with one write per loan per tick.

## Ownership and property rights (SRS 4.5)

The kernel's holder stays the one who holds and uses. Legal ownership of a firm stays the single `owner` reference, as in `business.rs`. Shares as claim entities come later, when a model needs several owners.

Collateral in the first credit model is units of a named resource that the debtor holds, such as capital. It is recorded on the claim as `pledged`.

A lien does not freeze the units. Wear may lower them, and that is the creditor's risk. The lien gives priority at insolvency. A sale that would take the debtor's holding below its pledged total is refused by the module that sells. Only `business.rs`'s liquidation sells capital today, and that runs inside resolution.

Rejected:

- A separate legal-owner property on each asset. Nothing yet separates owning from holding except liens.

## Valuing goods and capital

Each resource has a valuation rule. The rule lives in a module (SRS 4.5, item 5). It uses i64 with i128 intermediates.

The first rule is replacement cost. It is the formula `business.rs` already uses: `labour_per_capital` times the lowest wage asked by a worker holding labour, rounded down.

The valuation is used for net worth and balance-sheet insolvency only. It is never used in a zero-sum check.

Rejected:

- Historical cost. It needs a purchase record per unit.
- Last market price. Thin markets swing equity and trigger insolvency by noise.

Either can be another rule later.

Amendment (the user, 2027-01-01, ticket 123): for the bank's lending limit against pledged units, the bank values a unit at `labour_per_capital` times the lowest wage asked by any active worker, whether or not it holds labour. Replacement cost is 0 whenever no worker holds labour, which would stop all secured lending. Net worth and the balance-sheet matrix keep replacement cost.

## Insolvency (ticket 110)

The order of payment is:

1. Each secured creditor, from the sale of its pledged units, up to its claim.
2. What is left of a secured claim joins the unsecured.
3. Unsecured creditors, pro rata, from what remains.
4. Then the owner or heir.

Pro rata is by largest remainder. Each creditor gets its share rounded down. The leftover units go one each to the largest remainders. Ties are broken by one draw from a named random stream. Creditors are first sorted by entity id, so the result never depends on iteration order.

Example: 100 among 3 equal claims gives 33, 33, 33. The 1 left over goes to one drawn creditor.

A write-off ends the unpaid claim. The creditor's asset falls, and so does its equity. No deposit changes and no money is destroyed.

Amendment (the user, 2027-01-02, ticket 110): while one bank is the only creditor, 110 pays that creditor from all the closing firm's money and writes off the rest. Pro rata shares and the ranking of secured before unsecured claims move to ticket 126 (several creditors). A closing debtor with open claims from more than one creditor stops the run, naming the claims, until 126 is built.

Debt never vanishes by itself (SRS 6.5). An entity that is the debtor of an open claim cannot end except through resolution.

## When the check runs

There are two levels.

Per transaction (SRS 6.1), the kernel runs invariants on the touched entities only. There are two of them. The first is the money check from the section on who creates and destroys money. The second checks that each touched claim is well formed: its creditor and debtor exist, and its amounts are not negative.

At each tick end (ticket 44), the full balance-sheet and flow matrices are checked.

Budget: 44's full check may add at most 5% to the median tick in `docs/benchmarks/before-44.md` at both scales. At 10,000 people the median is 23,263 us. At 300,000 people it is 816,724 us. If the check goes over budget, 44 returns to the user. It does not skip ticks.

## Model neutrality (AC-13)

The kernel knows no bank, money, claim or owner.

Models without these modules run unchanged, byte for byte. The fingerprint job proves it.

`fixed_money` and `issued_money` keep working. The `issued_money` check is the only existing code that changes, and it changes only to sum over all issuers.

## Consequences

- 44 builds the matrix from claims, `money`, the issuers' totals and the valuation rule. It stores no balance sheet.
- 109 builds the bank module: loans, deposits, interest, dividend and capital requirement.
- 110 builds resolution on the priority, write-off and pro rata rules in this ADR.
- Several banks, reserves and settlement need a new ADR or an amendment.
- A household cannot hold cash beside deposits. A model that needs it needs a new decision.
