# 110: Insolvency and debt resolution

**Status:** ready-for-agent
**Level:** Critical (it destroys money, books losses and decides who is paid first)
**Blocked by:** 109, 123 (both resolved; 46 resolved)
**SRS:** 6.5, 8.5, 3.2; ADR 0015, "Insolvency (ticket 110)" (amended by the question below)
**Test seams:**
- a new `crates/mechanisms/tests/insolvency.rs`, through `catalogue()` and `step_days`, with worlds from `business_over_the_bank` in `tests/common/bank.rs` plus `claim`, and, for the sale cases, `liquidation`, `worker`, `wage` and `offer_labour` as in `bank_collateral.rs:529-550`
- `accounting::balance_sheet` and `accounting::flows`
- `npm run check:kernel-deps` and `check:fingerprint`
- every existing `bank*.rs` and `business*.rs` test, unchanged, including `bank_collateral.rs:493` and `:529` (which run with `claim` null)

**Test command:** while iterating, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-mechanisms --test insolvency`; before merge, `npm run check`.

## Goal

When a business in debt closes, its creditor is paid before its heir (SRS 6.5, 8.5). What cannot be paid is written off: the bank's equity falls and no money is destroyed. Without this, debt carries no downside, and in 124 the first bakery that closes with a loan stops the run. Bankruptcy comes out of the model itself: a firm short of money closes under `business`'s own rules. Nothing forces the outcome from outside.

Triaged by the economist and dev together (2027-01-02); the economist decided.

## Scope

**Trigger.** An indebted firm closes under `business`'s existing rules (`close_below`, or `idle_days`, with or without `liquidation`) while `claim` is set. Arrears are not the test: a firm up to date on its payments that holds 0 money and closes is resolved too, and owes its principal. This is a liquidity trigger. The bank never forces a closure. Arrears stay 109's contractual default, which blocks new loans. Balance-sheet insolvency can be read from `accounting` net worth but triggers nothing.

**110 builds** (kernel unchanged; `business.rs` changes, because only `business` decides closure and has the buyers, and its `close()` and `sell()` pay the heir today):
- **An optional `claim` parameter on `business`** (the claim type; default null). With null, `business` behaves as today, byte for byte. The events `resolve` and `write_off` are declared only when `claim` is set, as `liquidate` is.
- **The sale.** With `claim` set, `sell()` pays the proceeds to the closing firm itself, not the heir. In the same transaction `pledged` becomes min(`pledged`, units held after the sale), so the lien passes even after wear.
- **Resolution in `close()`** (covers all three closure paths). Owed = `principal` + `arrears`. The firm's money pays it, arrears first. Each payment is destroyed, since the creditor is an issuer (its type has `destroyed`; no new parameter). The rest is written off in one transaction: `principal`, `arrears` and `remainder` set to 0, the claim ends, the firm ends, the capital goes to the recipient. Money left over goes to the heir.
- **Strict priority.** If anything was written off, the heir gets no money, goods or labour; they go to the recipient.
- **Interest accrued since the last servicing is forgiven**, remainder included (the bank's `year` is not on the claim). A firm that closes the day before servicing escapes up to one period (about 20 on 5,000 at 5% over 30 days). The module text says so.
- **One creditor only.** A closing debtor whose open claims have more than one creditor stops the run, naming the claims, until a ticket on several creditors exists.
- **Docs.** The `business` module texts; `bank.rs:436` becomes "…stops the run unless `business` has `claim` set"; `docs/creating-worlds.md`. Check the texts pinned by `descriptions.rs` and the docs tests.

**Left to others:**
- **New ticket 126, several creditors:** pro rata by largest remainder, secured before unsecured, the bank taking pledged units in kind.
- **New ticket 127, default rules:** grace periods, penalty interest, restructuring, bank-forced closure, a balance-sheet trigger.
- **New ticket 128, bank insolvency:** a bank with equity below 0 pays no dividend and cannot lend (110 adds nothing to that); recapitalisation.
- **124:** its flagship has no `liquidation`, so collateral recovers nothing there even though the loan-to-value limit still binds. 124 must say so.

## Acceptance criteria

All examples use 123's world: `ltv_bp` 5,000, `labour_per_capital` 40, `hours_per_capital` 8, workers asking 60, 75 and 90; worker 6 holds labour (`offer_labour`). The bank values a unit at 2,400. With `liquidation` 50 the sale price is 50 × 40 × 60 / 100 = 1,200. Each buyer is a firm with no bread, 1,000,000 money and 10 units, so it wants ((80 + max(40, 20)) − 80) / 40 = 1 unit. F's money at closure is set by the world; the figures are one instance of the rule.

- [ ] **A, fully paid, with a surplus.** F owes 5,000 with `pledged` ceil(50,000,000 / 12,000,000) = 5, holds 6 units and 3,000 money, and closes. Six buyers buy 1 unit each for 7,200, paid to F, which then holds 10,200. The bank destroys 5,000; the heir gets 5,200; the claim ends. Bank equity changes by 0; the money supply falls by 5,000. Capital: F −6, buyers +6.
- [ ] **B, wear leaves a shortfall.** F owes 12,000 with `pledged` 10; wear (or a removal stub) leaves 6 units; F has 0 money. Six buyers pay 7,200. In each sale transaction `pledged` becomes min(`pledged`, units held after), reaching 0 after the last. The bank destroys 7,200 and writes off 4,800. Bank equity −4,800, money supply −7,200, heir 0; bread and labour go to the state.
- [ ] **C, flagship-like, nothing sold.** No `liquidation`; `close_below` 1. F borrowed 2,000 with `pledged` 2, holds 3 units and 4 bread, and closes at 0 money with arrears a from a servicing it could not pay. The bank gets 0 and writes off 2,000 + a; its equity falls by 2,000 (arrears are not on its balance sheet). The money supply is unchanged. The 3 units and 4 bread go to the state. The run does not stop.
- [ ] **D, current debtor.** F with arrears 0, principal 1,000 and 0 money closes. It is resolved: 1,000 written off.
- [ ] **E, one creditor only.** F closes owing the bank and a household (a hand-built claim that moves no money). The run stops, naming both claims.
- [ ] **F, strict priority.** In B and C the heir's money, bread and labour do not change. In A the heir gets 5,200 and F's bread.
- [ ] **Consistency.** 44's check passes every tick of a 360-tick run with several firms, closures with and without a sale, and a wage fall. `resolve` and `write_off` each net to 0. Capital and bread are conserved. In each transaction the change in money held equals the change in (issued − destroyed).
- [ ] **Neutrality.** With `claim` null, every `bank*.rs` and `business*.rs` test passes unchanged, `bank_collateral.rs:493` and `:529` included. AC-01, `growth_village`, `growth_village_with_accounting` and `check:fingerprint` are unchanged byte for byte. `git diff develop...HEAD -- crates/kernel` is empty and `check:kernel-deps` passes.
- [ ] **Arithmetic.** Every sum is checked; an overflow stops the run with an error, never wraps.
- [x] The user approves the criteria and seams.

## Questions for the user (answered: decision 7)

1. **Amend ADR 0015's insolvency section?** It gives 110 pro rata shares and secured-before-unsecured ranking. Today neither has a production path: one bank, lending only to firms, is the only creditor, so they could be tested only on hand-built claims.
   - (a) Defer them to the several-creditors ticket. 110 pays the one creditor from all the firm's money and stops the run if there are two. *Recommended:* less code that never runs, and the limitation is loud, not silent.
   - (b) Build them now, as the ADR says.

## Decisions

1. **Economist (2027-01-02):** the trigger is an indebted firm closing under `business`'s rules (liquidity). No bank-forced closure; no balance-sheet trigger in 110.
2. **Economist (2027-01-02):** resolution lives in `business` (`claim` parameter), not the bank. `business.rs` changes because it owns closure and buyers; the kernel is unchanged.
3. **Economist (2027-01-02):** with no sale, pledged units go to the recipient with the rest of the capital; the shortfall is written off.
4. **Economist (2027-01-02):** strict absolute priority. After any write-off, goods and labour go to the recipient, not the heir. An unpaid creditor sees them go to the state; that is the assumption, not a defect.
5. **Economist (2027-01-02):** interest since the last servicing is forgiven, remainder included; arrears are paid before principal.
6. **Economist (2027-01-02):** open the tickets several creditors (126), default rules (127) and bank insolvency (128).
7. **The user (2027-01-02):** question 1 (a): defer pro rata and secured ranking to 126; ADR 0015 amended.
8. **The user (2027-01-02):** criteria and seams approved; ready-for-agent.

## Notes from 123

- `pledged` never falls while a claim is open (123, Decision 7), so after wear or transformation it can exceed the units the debtor holds. Resolution seizes at most min(`pledged`, held) (see "The sale" above).

## Progress

- [x] 1. `claim` parameter; a closing debtor pays from its money (arrears first, destroyed) and the rest is written off; strict priority sends the rest to the recipient (D).
- [x] 2. With nothing sold, the bank gets nothing; goods and capital go to the state, not the heir (C, F). Passed on arrival; kept as protection.
- [x] 3. With `claim` set, a sale pays the closing firm and each sale sets `pledged` to min(`pledged`, units held after); the shortfall is written off (B, F).
- [x] 4. A claim paid in full ends with its remainder forgiven; the surplus and the goods go to the heir (A, F). Arrears are paid before principal.
- [x] 5. A closing debtor whose open claims have more than one creditor stops the run, naming the claims, before anything is committed for it (E).
- [x] 6. Consistency over 360 ticks with sales, no-sale closures, write-offs and a wage fall; neutrality of event kinds; overflow stops the run. Passed on arrival; kept as protection.
- [x] 7. Docs: `business` texts, `bank.rs` limits, `docs/creating-worlds.md`, regenerated model docs.
- [x] 8. Review: a claim type without `pledged` (a bank without collateral) no longer stops a sale.
- [x] 9. Review: install refuses an unknown claim type or one missing `creditor`, `debtor`, `principal`, `arrears` or `remainder`; remainder forgiveness and two creditors with a sale protected; text typos fixed.
- Note (review): the write-off is its own `write_off` transaction committed just before `close`, not merged into it, so that `resolve` and `write_off` are separate event kinds as the Consistency criterion requires.
