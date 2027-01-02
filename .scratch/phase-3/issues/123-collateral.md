# 123: Collateral: pledged capital limits lending, and a lien blocks transfers

**Status:** ready-for-agent
**Level:** Critical (limits on money creation, liquidation)
**Blocked by:** 109
**SRS:** 4.5, 6.4, 6.5, 3.2, AC-13; ADR 0015 (amended, decision 4)
**Test seams:**
- `crates/mechanisms/tests/bank_collateral.rs`, through `catalogue()` and `step_days`, with worlds in `tests/common/bank.rs` (from 109)
- `accounting::balance_sheet` and `accounting::flows`
- a checkpoint round-trip
- `npm run check:kernel-deps` and `check:fingerprint`
- 109's `bank*.rs` tests, unchanged

**Test command:** while iterating, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-mechanisms --test bank_collateral`; before merge, `npm run check`.

## Goal

Lending can be limited by the value of capital the borrower pledges (a loan-to-value limit). The pledged units are recorded on the claim as `pledged` and cannot be transferred away while the claim is open. This is the collateral channel (Kiyotaki and Moore 1997; Bernanke, Gertler and Gilchrist 1999): when wages fall, pledged capital is worth less and credit shrinks. The amplification emerges; no rule imposes it. It also gives 110 its secured creditors.

Split from 109 on the economist's triage, decided by the user (2027-01-01).

## The valuation problem

Replacement cost, as `business.rs` and 44 use it, is `labour_per_capital` × the lowest wage asked by an active worker holding labour. In `growth_village` no worker holds labour outside the labour phase, so the value is 0 there (44, decision 5). The user chose rule B (decision 1): the lowest wage asked by **any** active worker, held labour or not, times `labour_per_capital`. It exists in every phase, moves with wages and keeps no state.

Under B in the flagship: at a wage of 1, a unit is worth 40. A bakery with about 105 units can borrow at most 105 × 40 × 50% = 2,100, about 3.5 days of its wage bill. So collateral, not the capital requirement, binds once the economy is in the trap. That is the model's own assumption at work; 124 reports it.

## Scope

**123 builds** (all in the `bank` module; `business.rs` and the kernel unchanged):
- **Optional parameters:** `collateral` (a resource, default null); `ltv_bp` (no default when `collateral` is set, 1 to 10,000); `worker`, `wage` and `labour_per_capital`, the inputs to rule B.
- **With `collateral` null,** the module behaves exactly as in 109, byte for byte.
- **Unit value** v = floor(`labour_per_capital` × lowest `wage` among active workers); 0 with no active worker.
- **Lending limit per borrower:** limit = floor(held × v × `ltv_bp` / 10,000), in i128, checked into i64. Grant = min(request, limit − principal, capital room), in 109's `lend` order.
- **Pledged at each draw:** `pledged` = ceil(principal after the draw × 10,000 / (v × `ltv_bp`)). Never more than held, since the grant respects the limit. Unchanged by repayment; the lien ends with the claim.
- **The lien,** a per-transaction invariant: a `Change::Transferred` of the collateral resource away from a debtor is refused, naming the claim, if the debtor then holds less than the sum of `pledged` on its open claims. `Removed` (wear) and `Transformed` are allowed; the ADR says the lien does not freeze the units. Transactions with no such transfer cost one scan of their changes.
- **ADR 0015 amendment** (decision 4).
- **Docs:** the module description and its section in `docs/creating-worlds.md`.

**Left to others:**
- 110: how resolution sells pledged units to the secured creditor, and the priority order.
- No margin calls: when the value falls, the bank stops new lending but asks for nothing back.
- No valuation for net worth; 44's rule stays.

## Acceptance criteria

All examples use 109's parameters plus `ltv_bp` 5,000 and `labour_per_capital` 40.

- [ ] **Install.** With `collateral` null, every 109 `bank*.rs` test passes unchanged. With `collateral` set, install is refused, naming the reason, when the claim type lacks `pledged`; `ltv_bp` is missing or outside 1 to 10,000; the resource is unknown or not storable; `worker` or `wage` is missing; `labour_per_capital` is below 1.
- [ ] **Valuation (rule B).** Active workers ask 60, 75 and 90; an ended worker asks 50. v = 40 × 60 = 2,400, also in a phase where no worker holds labour. With no active worker, v = 0 and nothing is lent against collateral.
- [ ] **Loan-to-value limit.** F holds 10 units and 0 money and wants 15,000. Limit = 10 × 2,400 × 5,000 / 10,000 = 12,000, so F draws 12,000; `pledged` = ceil(120,000,000 / 12,000,000) = 10.
- [ ] **Pledged rounds up.** A loan of 5,000 gives `pledged` = ceil(50,000,000 / 12,000,000) = 5. Check: 5 units secure 6,000 ≥ 5,000; 4 secure 4,800 < 5,000.
- [ ] **Top-up.** Principal 5,000, `pledged` 5, 10 units held, asks 9,000: room 12,000 − 5,000 = 7,000, so F gets 7,000; principal 12,000, `pledged` 10.
- [ ] **Value falls.** The lowest ask drops to 30: v = 1,200, limit 6,000 < principal 12,000. No new loan, no forced repayment, `pledged` stays 10.
- [ ] **Limits combine without order bias.** Capital room 500; F1 and F2 each ask 400 with 1,000 of own room: the first in the `lend` draw gets 400, the second 100. If F2's own room is 50, F2 gets 50 whatever the order. (Tested with 40: each unit adds 40 of limit in the test world, so limits move in steps of 40.) Same seed, same result; another creation order, same result by role.
- [ ] **Lien.** F holds 10 units with `pledged` 6. Transferring 5 to G is refused, naming the claim; transferring 4 is accepted. From 10 again: wear removing 5 is accepted; then transferring 1 is refused. Once principal and arrears reach 0 the claim ends and transferring all units is accepted.
- [ ] **Inherited.** A `business` liquidation or closure of a debtor with pledged units stops the run, naming the claim; documented, 110 resolves it. `git diff develop...HEAD -- crates/mechanisms/src/business.rs` is empty.
- [ ] **Arithmetic.** 10^12 units × v 10^9 × 10,000 = 10^25 fits in i128. A limit or `pledged` that does not fit in i64 stops the run with an error, never wraps.
- [ ] **Stock-flow consistency and checkpoint.** 44's check passes every tick of a 360-tick run with collateral, several firms and a fall in wages. A checkpoint holding `pledged` round-trips and matches an uninterrupted run.
- [ ] **AC-13 and kernel.** Without `bank`, AC-01, `growth_village`, `growth_village_with_accounting` and `check:fingerprint` are unchanged byte for byte. `git diff develop...HEAD -- crates/kernel` is empty and `check:kernel-deps` passes.
- [x] The user approves the criteria and seams.

## Questions for the user (answered: decisions 1–5)

1. Valuation rule. 2. Where the lien lives. 3. How much is pledged. 4. ADR amendment. 5. `ltv_bp` default. (Full options in the economist's triage of 2027-01-01.) For information: with one bank as the only creditor, secured and unsecured rank the same at insolvency, so 110 does not strictly need 123; the user's order stands.

## Decisions

1. **The user (2027-01-01):** valuation rule B, `labour_per_capital` × the lowest wage asked by any active worker.
2. **The user (2027-01-01):** the lien is an invariant in `bank` on transfers of the pledged resource; `business.rs` unchanged.
3. **The user (2027-01-01):** just enough units are pledged to secure the principal at each draw; no blanket lien.
4. **The user (2027-01-01):** amend ADR 0015: the bank values pledged units with rule B for the lending limit; net worth keeps replacement cost.
5. **The user (2027-01-01):** `ltv_bp` has no default; the tests use 5,000.
6. **The user (2027-01-01):** criteria and seams approved; ready-for-agent.
7. **The user (2027-01-02):** `pledged` never falls while the claim is open: at a draw it is the larger of the old value and the new requirement (both reviewers found a rise in value freed units at a top-up).

## Progress

- [x] Install: collateral parameters and their refusals.
- [x] Loan-to-value limit (rule B valuation) and `pledged` at each draw.
- [x] Valuation with no active worker, rounding up, top-up, falling value, combined limits (passed once the limit was in).
- [x] Lien: transfers below the pledged units refused, naming the claim; wear allowed; lifted when the claim ends.
- [x] Inherited: business closure and liquidation sale of pledged units stop the run.
- [x] Arithmetic: i128 products checked; limits beyond i64 or i128 stop the run.
- [x] Stock-flow consistency over 360 ticks with a wage fall; checkpoint round-trip with `pledged`.
- [x] Pledged never falls while the claim is open (Decision 7).
