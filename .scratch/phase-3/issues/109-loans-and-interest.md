# 109: Loans and interest, created by a bank

**Status:** resolved
**Level:** Critical (money creation)
**Blocked by:** none (44 and 108 resolved)
**SRS:** 6.1, 6.2, 6.4, 8.3 (working capital), 16.1, 17.2, 3.2, AC-03, AC-13; ADR 0015
**Test seams:**
- `crates/mechanisms/tests/bank*.rs`, through `catalogue()` and `step_days`, with worlds in `tests/common/bank.rs`
- `accounting::balance_sheet` and `accounting::flows` (existing public API) to read the rows
- new `tests/issued_money_issuers.rs` and `tests/accounting_bank.rs`; the existing `issued_money*.rs` and `accounting.rs` stay unchanged
- a checkpoint round-trip
- optional: a public pure `maths::interest(principal, rate_bp, ticks, remainder, year)` to test overflow at the edges
- `npm run check:kernel-deps` and `check:fingerprint`
- the existing `econlab-bench` commands of `after-44.md`, for the budget

**Test command:** while iterating, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-mechanisms --test bank` (plus the file at hand); before merge, `npm run check`.

## Goal

An opt-in `bank` module, as ADR 0015 decides. A firm short of cash borrows from the one bank. A new loan creates a claim and a matching deposit, and repayment destroys it. Interest is exact and lazy, in whole numbers. The bank's profit goes to its owner above a capital requirement.

Why (economist, 2026-12-29): in the flagship study, bakeries hire only 78% of the hours their capital could use (4,220 of 5,381), because cash runs out first. Credit may raise hiring. But the study's §5 names demand leaks (satiation saving, payouts to satiated owners) as the root cause and ranks credit fifth, so booms and busts (pattern 2) are **not** a criterion of 109; ticket 124 pre-registers a direction only.

## Scope

**109 builds:**

- **`issued_money`'s invariant summed over every named issuer** (decision 11). Its `issuer` parameter accepts a comma-separated list of types; the issuers are the active entities of those types at install, each type with exactly one, every total starting at 0, and the starting money recorded on the first listed. The check sums the rise in (issued − destroyed) over those entities only. With one issuer this is today's check. No total may fall. An entity of an issuer type created later creates no money.
- **`accounting` with several issuers.**
  - `issuer` accepts a comma-separated list of types.
  - A new optional `bank` parameter changes how the sheet is presented, per ADR 0015. The money row becomes holders +deposits and the bank −deposits. A `reserves` row shows the bank +R and the state issuer −R, with R = that issuer's issued − destroyed. R is derived and never stored.
  - The tick-end check keeps the one test that can fail: the sum of money equals the sum over issuers of (issued − destroyed). The presented rows sum to 0 by construction.
- **The `bank` module.**
  - Conflicts with `fixed_money`. Requires the `money` interface and `accounting`, with the bank's claim type as `claim` and the bank among the issuers.
  - Exactly one active bank. Its type holds `issued`, `destroyed` and an `owner` reference, and no `money`.
  - It declares the claim type with the ADR's properties: `creditor`, `debtor`, `principal`, `rate_bp`, `accrued_since`, `remainder`, `arrears`. `pledged` is left to 123.
  - Parameters with no default: `year` in ticks (ADR), `rate_bp`, `capital_bp`, `minimum_capital`, `repay_bp`, `capital`, the period `every`, and the lending and servicing phases.
- **Capitalisation at install.** The owner pays in `capital` from its deposit: owner −capital, bank `destroyed` +capital, equity = capital. Install is refused if the owner holds less.
- **Equity is derived:** reserves + loans − deposits = loans − (bank issued − bank destroyed). Loans are the sum of `principal` over the bank's claims.
- **Borrowing decision (financing gap, pecking order).**
  - Each lending tick, an active borrower wants `wants` × `per` money. `wants` is a whole-number borrower property, `hiring` in `business` models; `per` is, for example, `keep_per_hour`.
  - If it holds less, it asks for the difference.
  - Internal funds come first, then debt: Myers and Majluf (1984). Credit demand equals the financing gap as in Delli Gatti et al. (2005, 2010) and Riccetti, Russo and Gallegati (2015).
  - `business.rs` is not changed.
- **Lending decision.**
  - No new lending to a borrower with `arrears` > 0 (standard bank practice).
  - Total lending is capped by the capital requirement: equity ≥ `capital_bp` × loans / 10,000, so room = floor(equity × 10,000 / `capital_bp`) − loans.
  - Requests are served in a random order from the named stream `lend`, drawn over ids sorted first. Each gets min(request, room left), so partial grants happen.
  - Fixed `rate_bp`; no risk pricing in 109.
- **One revolving claim per borrower.**
  - A draw first carries the accrued interest into `remainder` (question 7), resets `accrued_since`, and adds to `principal`.
  - When `principal` and `arrears` are both 0 the claim ends. The next draw creates a new claim.
- **Servicing, at each `every` period end, in separate events `interest` and `repay`.**
  - interest = floor((principal × rate_bp × ticks + remainder) / (10,000 × year)), in i128, checked back into i64. The remainder is carried.
  - Due = arrears + interest + instalment, where instalment = ceil(principal × `repay_bp` / 10,000).
  - The bank takes min(due, money) from the deposit: arrears first, then interest, then principal. Unpaid interest goes to `arrears`; unpaid principal stays in `principal`.
  - What is paid raises the bank's `destroyed`. The borrower's money never goes below 0.
  - Arrears bear no interest (110 decides penalty interest).
- **Dividend, after servicing.**
  - The bank pays equity − max(`minimum_capital`, ceil(`capital_bp` × loans / 10,000)), if positive, to its owner, raising `issued`.
  - If the owner is not active, nothing is paid.
  - `minimum_capital` is a floor for the dividend only; lending is capped by `capital_bp` alone (question 4).
- **Declared events:** `capitalise`, `lend`, `interest`, `repay`, `dividend`.
- **Docs:** the module description with rule and sources, and its section in `docs/creating-worlds.md`. The description and docs state that the bank's servicing must be listed before `business` and `payout` in their shared phase.

**Defaults stated, not asked** (object if wrong):
- No interest on deposits.
- No reserve requirement. Reserves are shown only, and may go negative if the state withdraws deposits the bank created (that reads as an overdraft at the issuer; settlement is for the several-banks ticket).
- Interest is recognised when paid. The claims row shows principal only.
- Only firms borrow; households do not.

**Left to others:**
- 123: collateral and `pledged`, the loan-to-value limit, and the liquidation lien.
- 110: default, grace periods, penalty on arrears, write-off, priority and pro rata, and closing an indebted firm.
- 122: whether buyers borrow for capital purchases.
- 124: the bank in `growth_village`, its benchmark and the exploratory run.
- Several banks, reserves and settlement (SRS 6.3): a new ADR.
- Lending existing money as a real module, risk-priced rates, and a policy rate.

**Rules checked for imposed outcomes:**
- The financing gap targets each firm's own cash, not an aggregate.
- The fixed `rate_bp` is an exogenous price. It is documented as such.
- The ADR's dividend rule, "pay all above requirement", makes bank capital pro-cyclical. That is an emergent amplifier, acceptable.
- Without a minimum capital, zero equity and zero loans would be an absorbing state (no loans, so no interest, so no equity). That is why question 4 adds the floor.
- No rule targets credit growth, cycles or any pattern.

## Interface (fixed by the Master at delivery, so tests and code agree)

`bank` module parameters:
- Types and properties (text): `money` (the money property), `bank` (the bank's type; it carries `issued`, `destroyed` and an `owner` reference), `claim` (the claim type), `borrower` (borrower type), `wants` (the borrower's whole-number property).
- Whole numbers, none with a default: `per` (≥ 0), `year` (≥ 1), `rate_bp` (≥ 0), `capital_bp` (1 to 10,000), `minimum_capital` (≥ 0), `repay_bp` (0 to 10,000), `capital` (≥ 0).
- Text: `every` (the servicing period), optional `at` (as other periodic modules), `lend_phase`, `service_phase`.
- Events: `capitalise`, `lend`, `interest`, `repay`, `dividend`. Random stream: `lend`.
- `issued_money` lists the bank type among its `issuer` types, after the state issuer; `accounting` lists both in `issuer`, with `claim` set to the bank's claim type.

## Acceptance criteria

All examples use year 360, `rate_bp` 1,200, `capital_bp` 800, `minimum_capital` 1,000, `repay_bp` 2,500 and servicing every 30 ticks. The state issuer is C, the bank B, its owner H and a firm F, unless an example says otherwise. C starts with issued 5,000 for H's starting 5,000.

- [x] **Install and configuration.**
  - A manifest with `bank` and `fixed_money` is refused before execution.
  - Install is refused, naming the reason, for: a bank type holding `money`; no active bank, or more than one; a missing `year` (no default); a claim type lacking an ADR property; `accounting` missing or not set to the bank's claim type and issuers; an owner holding less than `capital`.
- [x] **Money check over all issuers.**
  - Accepted: a transaction where a second named issuer's `issued` rises by 1,000 and a holder's money by 1,000.
  - Refused: the same through an entity of an issuer type created after install (the existing guard test).
  - Refused: money rising by 1,000 with no total moving.
  - Refused: any issuer's total falling.
  - The existing `issued_money*` tests pass unchanged.
- [x] **Capitalisation.** H holds 5,000 and pays in 2,000: H 3,000, B `destroyed` 2,000, equity 2,000, reserves 5,000, deposits 3,000. The identity holds: 3,000 = 5,000 + 0 − 2,000.
- [x] **A loan creates money.** F holds 0 and wants 10 × 100 = 1,000. It draws 1,000.
  - The claim has creditor B, debtor F, principal 1,000, `rate_bp` 1,200, `accrued_since` = the tick, remainder 0 and arrears 0.
  - F's money is 1,000, B's `issued` 1,000, and the money supply is up 1,000.
  - Claims row: B +1,000, F −1,000.
  - Deposits 4,000 = reserves 5,000 + loans 1,000 − equity 2,000.
- [x] **Financing gap.** F holding 400 and wanting 1,000 borrows 600. Holding 1,200, it borrows nothing.
- [x] **Exact lazy interest.**
  - A claim of 100,000 at 500 bp, with its principal unchanged, is paid every 30 ticks for 360 ticks. The payments are 416, 417, 417, repeated four times: exactly 5,000, with remainder 0 at the end.
  - Rounding each tick down with no carry would give 13 × 360 = 4,680.
- [x] **Accrual before a principal change.** 1,000 is drawn at tick 0 and topped up by 500 at tick 10; the claim is paid at tick 30.
  - At the draw, remainder = 12,000,000.
  - At tick 30, (1,500 × 1,200 × 20 + 12,000,000) / 3,600,000 = 48,000,000 / 3,600,000 gives 13 paid, with remainder 1,200,000 (one third of a unit).
  - Checked by hand: 3.333 + 10 = 13.333.
- [x] **Servicing destroys money.** F draws 1,000 at tick 1 and holds 1,000 at tick 30.
  - Interest = 1,000 × 1,200 × 29 / 3,600,000 = 9, remainder 2,400,000.
  - Instalment = ceil(1,000 × 2,500 / 10,000) = 250.
  - F pays 259 and is left with 741. Principal 750. B `destroyed` +259. Money supply −259. Equity 2,009 (+9).
  - A claim whose principal and arrears reach 0 ends, and F's next draw creates a new claim.
- [x] **Arrears.** F holds 5 at tick 30 and owes 9 + 250. It pays 5, all of it to interest: arrears 4, principal 1,000, F 0.
  - While arrears are above 0, F is lent nothing.
  - At tick 60: interest = (1,000 × 1,200 × 30 + 2,400,000) / 3,600,000 = 10, remainder 2,400,000. Due = 4 + 10 + 250 = 264. F holds 300, pays 264, arrears 0, principal 750, F 36.
- [x] **Dividend above the requirement.** Continuing the servicing example: equity 2,009, loans 750.
  - Required = max(1,000, ceil(800 × 750 / 10,000) = 60) = 1,000.
  - H receives 1,009; B `issued` +1,009; equity 1,000.
  - Identity before the dividend: deposits 3,741 = 5,000 + 750 − 2,009. After it: 4,750 = 5,000 + 750 − 1,000.
  - If equity ≤ required, or the owner is not active, nothing is paid.
- [x] **Capital requirement rations credit, without order bias.**
  - Equity 1,000 at 800 bp allows loans of 12,500. With loans at 12,000, the room is 500. F1 and F2 each ask for 400: the first drawn gets 400 and the second 100.
  - Which one is first comes from the stream `lend`. The same seed gives the same result. Over seeds 1 to 20 each firm is served first at least once (Master, at delivery: a draw over sorted ids cannot give the same result by role when creation order swaps the ids, so the bias test is across seeds).
- [x] **Stock-flow consistency.**
  - With the bank loaded, 44's tick-end check passes every tick of a 360-tick run with several firms, arrears and dividends.
  - The rows `money`, `reserves` and `claims` each sum to 0.
  - The bank's net worth equals reserves + loans − deposits.
  - Each flow kind (`capitalise`, `lend`, `interest`, `repay`, `dividend`) nets to 0.
  - The bank's saving over a tick equals interest received minus dividend paid.
- [x] **Only the bank moves the bank's totals.** A rule that tries to change B's `issued` or `destroyed`, or a claim's `principal`, is refused. Money never goes below 0. Overflow in the interest arithmetic stops the run with an error and never wraps.
- [x] **Inherited from 44.** A borrower with an open claim that `business` closes stops the step, naming the claim. This is documented; 110 resolves it.
- [x] **Checkpoint.** A world with claims, remainder, arrears and `accrued_since`, saved and loaded, matches an uninterrupted run.
- [x] **AC-13.** Without `bank`, the AC-01 minimal economy, `growth_village`, `growth_village_with_accounting` and `check:fingerprint` are unchanged byte for byte.
- [x] **Kernel unchanged.** `git diff develop...HEAD -- crates/kernel` is empty and `check:kernel-deps` passes.
- [x] **Budget for the `issued_money` change, which is on the hot path.**
  - `growth_village` without the bank, with the commands in `after-44.md` on one commit against develop: median tick at most +3% at 300,000 people, and within the ±3% noise at 10,000.
  - Issuer types are found once at install, and names are compared before any type lookup.
  - Over budget returns the ticket to the user.
- [x] The user approves the criteria and seams.

## Questions for the user (answered: decisions 2–9, every default taken)

1. **Lending rule.** Is the financing-gap rule right: borrow up to `wants` × `per` minus own money; lend in random order up to the capital requirement; nothing to a borrower in arrears? *Default: yes.* It follows how firms fund payroll (internal funds first) and how banks refuse borrowers in arrears, and it targets no aggregate.
2. **Repayment schedule.** *Default:* one revolving claim per borrower, with interest plus `repay_bp` of principal (rounded up) due each period. Alternatives: term loans in equal instalments, one claim per draw (many entities); or bullet repayment at maturity.
3. **Parameter values** (no defaults, as the ADR asks for `year`). For tests: year 360, 1,200 bp, `capital_bp` 800 (Basel's 8% on corporate loans), `repay_bp` 2,500 a month. *Default:* models must set every one.
4. **Bank capital.** *Default:* the owner pays in `capital` at install, and the dividend keeps max(`minimum_capital`, `capital_bp` × loans). The floor is a small addition to ADR 0015: without it, a bank with no loans pays out all its capital and can never lend again. Real banks have a licensing minimum (EU CRD Art. 12).
5. **Collateral.** *Default:* move it to 123, before 110, because the replacement-cost value is 0 when lending runs in `growth_village`. 109 lends unsecured, limited by capital and arrears.
6. **Does `growth_village` get a bank now?** *Default: no.* It waits for 124, after 110, because any indebted closure stops the run until 110 exists. Name clash: `growth_village` already calls its `issued_money` issuer `bank`, so the new type needs another name, for example `lender`.
7. **Interest accrued at a draw.** The ADR does not say where it goes. *Default:* carried in `remainder`, in units of 1/(10,000 × year), and paid at the next servicing; not charged at the draw. Cost: `remainder` overflows i64 near principal × rate_bp × ticks ≈ 9.2e18 (10^12 at 1,000 bp over 360 ticks is 3.6e17, which fits); an overflow stops the run. Alternative: a new `accrued` property, cleaner but an addition to the ADR's list.
8. **The `fixed_money` level check** from 44's review. *Default:* its own ticket, 125, not part of 109.

## Progress

- [x] 1. `issued_money`'s invariant sums over every issuer: a second issuer's rise is accepted; money rising with no total moving, or a total falling, is refused.
- [x] 2a. `bank` in the catalogue, refused with `fixed_money`, declaring its five events; optional `at` added (the descriptions test requires it of every periodic module).
- [x] 2b. Install refusals (via a new read-only `Setup::module_use` in econlab-model); refused with `fixed_money`; install refusals (bank holding money, not exactly one bank, missing `year`, claim type lacking a property, `accounting` missing or mismatched).
- [x] 3. Capitalisation at install; refused if the owner holds less than `capital`.
- [x] 4a. `accounting`'s `issuer` takes a list; each issuer's money-row column is −(issued − destroyed).
- [x] 4b. The `bank` parameter: money row as deposits, derived `reserves` row. Flows keep the unpresented form; the bank's saving per tick is checked in step 13.
- [x] 5. A loan creates money: `lend` event, claim, bank `issued`.
- [x] 6. Financing gap: borrow `wants` × `per` minus own money; nothing if enough.
- [x] 7. Exact lazy interest at servicing (416, 417, 417 × 4 = 5,000). Unpaid interest goes to `arrears`. Review note: an `interest` transaction is opened even when the interest is 0.
- [x] 8. Accrual carried into `remainder` before a principal change. Review note: new claims stay `Created`, never `Active`; the claim lookup scans living claims (a `shortcut:` comment).
- [x] 9a. Instalment and repayment destroy money (arrears, then interest, then principal).
- [x] 9b. A paid-off claim ends; the next draw opens a new claim.
- [x] 10. Arrears: partial payment to interest; no lending while in arrears; catching up.
- [x] 11. Dividend above max(`minimum_capital`, capital requirement); none if the owner is inactive. Servicing and dividend are one process, so the dividend follows every claim. Review note: no test yet for equity ≤ required paying nothing.
- [x] 12. Capital requirement rations credit in a seeded random order, independent of creation order.
- [x] 13. Stock-flow consistency over a 360-tick run with several firms (passed at once; kept as protection).
- [x] 14. Guards: only the bank moves its totals and `principal`; interest overflow stops the run.
- [x] 15. An ended indebted borrower stops the step, naming the claim (test-only ending, not a `business` closure; passed at once).
- [x] 16. Checkpoint round-trip mid-period with claims and remainders (passed at once).
- [x] 17. AC-13, kernel unchanged, budget, docs. Budget measured: −0.9% at 10,000 and −0.3% at 300,000 (`docs/benchmarks/after-109.md`); docs written; kernel diff empty; fingerprint green in CI (run 53169609788, commit b0b1d60). The docs say: in `business` models set `per` = `keep_per_hour`, or `pay` hands borrowed money above keep to the owner the same day (economist, triage of 124).

### Review round 1 (reviewer and economist, 2027-01-01): to fix

- [x] R1. Tests that should pass now (gaps): no dividend when equity ≤ required, and the loan-based requirement binding, ceil pinned (12,600 → 1,008); accrual example run to the servicing (12 paid, remainder 3,000,000); checkpoint asserts arrears > 0 at save; `capitalise` flow-checked; `issued_money_issuers` asserts the invariant's message; `accounting_bank`'s `plain` built without `bank`; guard rows for `creditor`/`debtor`; accounting's "bank must be listed in issuer" refusal; rationing: each firm first 4 to 16 times in 20 seeds.
- [x] R2. A top-up accrues at the claim's `rate_bp`, not the module's.
- [x] R3. Lending, servicing and loans count only claims whose creditor is the bank.
- [x] R4. A new claim sets `remainder` 0 and `arrears` 0 explicitly and is `Active`.
- [x] R5. A claim with `accrued_since` after the current tick is refused, naming the claim (checked subtraction).
- [x] R6. `accounting` refuses an issuer type listed twice.
- [x] R7. Install refuses: `issued_money`'s issuer list not matching `accounting`'s or lacking the bank type; the bank's `issued` non-zero before capitalising.
- [x] R8. No `interest` transaction when nothing is due (accrual left untouched).
- [x] R9. Refactor (the Master kept bank.rs's own reference check: `check::reference` also requires optional, mutable references, which would refuse models the ticket allows, untested): one debtor→claim map per lending call, early return when room is 0; use `check::reference`; accounting's description strings for several issuers and the reserves row.

### Review round 2

- [x] R10. R8 skipped the accrual before an instalment lowered principal (both reviewers, blocking); the `repay` transaction now accrues first.

## Decisions

1. **Economist triage on the user's delegation (2027-01-01):** 109 stays one ticket, about the size of 44. Collateral split to 123, credit in the flagship village to 124, the `fixed_money` level check to 125. Order 109 → 123 → 110 → 124; 125 any time. The Master checked every worked example by hand.
2. **The user (2027-01-01):** the financing-gap lending rule as proposed (question 1).
3. **The user (2027-01-01):** one revolving claim per borrower, interest plus `repay_bp` of principal each period (question 2).
4. **The user (2027-01-01):** no parameter defaults; the tests use year 360, 1,200 bp, `capital_bp` 800, `repay_bp` 2,500 (question 3).
5. **The user (2027-01-01):** add the `minimum_capital` floor to the dividend; ADR 0015 amended (question 4).
6. **The user (2027-01-01):** collateral moves to ticket 123 (question 5).
7. **The user (2027-01-01):** `growth_village` gets no bank in 109; ticket 124, after 110, with the type named `lender` (question 6).
8. **The user (2027-01-01):** interest accrued at a draw is carried in `remainder` (question 7).
9. **The user (2027-01-01):** the `fixed_money` level check is ticket 125 (question 8).
10. **The user (2027-01-01):** criteria and seams approved; ready-for-agent.
11. **The user (2027-01-01), during delivery:** only issuers named at install create money: `issued_money`'s `issuer` lists the types, and their active entities at install are fixed. The existing guard test (a second `bank` created later is refused) stays unchanged.
