# 44: Balance sheets with debt, checked as a stock-flow consistent matrix

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none (108 and 27 resolved)
**SRS:** 6.1, 6.4, 16.1, AC-03, AC-13, 3.2; ADR 0015
**Test seams:** `crates/mechanisms/tests/accounting*.rs` through `catalogue` and `step_days`; a test-only module in `tests/common` that creates claims; a checkpoint round-trip; an `econlab-bench` variant with the module loaded; `npm run check:kernel-deps` and `check:fingerprint`
**Test command:** while iterating `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-mechanisms --test accounting`; before merge `npm run check`

## Goal

An optional `accounting` module, outside the kernel, as ADR 0015 decides. Every claim is an entity, one entity's asset and another's liability. Each transaction is checked on the entities it touches, and each tick end the balance-sheet and transaction-flow matrices are checked exactly (Godley and Lavoie 2007). This unblocks banks, loans, interest, insolvency and taxes.

## Scope

- **44 builds:** the `accounting` module, with the issuer type and the claim type as parameters; the per-transaction check that a claim is well formed (ADR 0015's second invariant); the tick-end balance-sheet and flow matrices, built from claims, `money`, the issuers' totals and replacement-cost valuation; the benchmark against the 5% budget.
- **Left to 109:** the bank, the reserves row, deposit creation, interest, the dividend, and `issued_money`'s invariant summed over all issuers (it only matters once a second issuer exists). 44's matrix already sums the totals over every entity that carries them.
- **Left to 110:** priority, write-off and pro rata.
- **Lending existing money:** 44 uses a test-only module to create claims; a later ticket ships the real one.

## Acceptance criteria

- [ ] **Lending existing money under `fixed_money`.** A has 1,500 and B has 200. A lends B 1,000 on a claim (creditor A, debtor B, principal 1,000). Afterwards A has 500 and B 1,200. The money row is +1,700, equal to the fixed supply. The claims row is A +1,000, B −1,000, summing to 0. Net worth: A 1,500, B 200, the economy 1,700.
- [ ] **Under `issued_money`.** Three holders have 100 each; the issuer has issued 300 and destroyed 0. The issuer's column shows −300 on the money row, so the row sums to 0.
- [ ] **Real-assets row.** A firm holds 10 capital, `labour_per_capital` is 2 and the lowest wage asked is 5, so the row shows +100, exempt from the zero-sum rule. Economy net worth is 300 + 100 = 400.
- [ ] **Flow matrix.** Built at tick end from the tick's committed events (`World::events()` filtered to the current tick), by transaction kind. Each kind's money flows sum to 0 across entities, except issuance, which equals the change in issued − destroyed. For each entity, the change in net worth equals saving plus revaluation. Example: a firm pays a worker a wage of 50 and the worker buys bread for 30: worker saving +20, firm saving −20, rows sum to 0; if the lowest wage then rises from 5 to 6, the firm's capital of 10 is revalued +20 with no saving.
- [ ] **Badly formed claims are refused, naming the claim.** A claim with principal −5 is refused, and so is ending the debtor of an open claim.
- [ ] **The tick-end check stops the step and names the row.** A checkpoint edited so that money totals 301 while issued − destroyed is 300: the first tick-end check stops and names the row `money`.
- [ ] **The module refuses to install if its check phase is not the last phase of the schedule.**
- [ ] **Budget.** With the module on `growth_village`, the median tick is at most 5% above the same commit without it, at 10,000 and at 300,000 people (for reference, before-44.md × 1.05: 24,426 us and 857,560 us).
- [ ] **Order does not matter.** The result does not depend on the order entities are visited; rows are checked in a fixed order.
- [ ] **AC-13.** Without the module, the AC-01 minimal economy, `growth_village` and `check:fingerprint` are unchanged byte for byte.
- [ ] **Kernel unchanged.** `git diff develop...HEAD -- crates/kernel` is empty and `check:kernel-deps` passes.
- [x] The user approves the criteria and seams.

## Questions for the user (answered: decisions 4 and 5)

1. **Valuing goods** such as bread stock: ADR 0015 values only capital. *Default:* goods show in units at value 0 until a model needs them.
2. **No worker holds labour,** so replacement cost is undefined. *Default:* capital is valued at 0, as `business.rs` sells nothing then.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. The user (2026-12-23): the Phase 3 accounting ADR is drafted after the docking (ticket 43), not before. Replaced on 2026-12-29: the ADR came first.
3. The user (2026-12-31): ADR 0015 approved; it binds this ticket.

4. **The user (2026-12-31):** goods such as bread stock count at value 0 until a model needs them.
5. **The user (2026-12-31):** with no worker holding labour, capital counts at value 0.
6. **The user (2026-12-31):** criteria and seams approved; ready-for-agent.
7. **The user (2027-01-01):** the first measurement was over budget (median +63% at 10,000 people, +65% at 300,000, same commit 920131d). One optimisation round, then re-measure; still over 5% returns to the user.

## Progress

- [x] 1. `accounting` in the catalogue; `balance_sheet` money row, net worth and economy under `fixed_money`.
- [x] 2. Lending existing money: the `claims` row, creditor +principal, debtor −principal.
- [x] 3. Issuer column −(issued − destroyed) on the `money` row under `issued_money`; the row is exempt with no issuer.
- [x] 4. Exempt `real_assets` row at replacement cost (`labour_per_capital` × lowest wage asked by a worker holding labour); 0 with no such worker.
- [x] 5. Per-transaction `claims` invariant: a touched claim with a null or missing creditor or debtor, or a negative amount, is refused, naming the claim.
- [x] 6. Ending the debtor of an open claim is refused, naming the claim; ending anyone else is not.
- [x] 6b. Only `principal` or `arrears` above 0 keep a claim open (ADR 0015).
- [x] 7. Install refuses unless `phase` is the manifest's last phase (`Setup::phases()` added to econlab-model).
- [x] 8. Tick-end `check` process in the last phase: each non-exempt row must total 0, else the step stops naming the row; no state kept between ticks.
- [x] 9. `flows`: rows by event kind (holders' money change, issuer's −Δ(issued − destroyed)), each totalling 0; saving per entity including net claims.
- [x] 10. `revaluation`: change in each entity's real-asset value over the tick, with tick-start values rebuilt from the events.
- [x] 10b. Entities created in the tick enter the flows at their creation values, in the creating event's kind.
- [x] 11. The tick-end check also checks the flows: each kind nets to 0 (naming the kind), and each entity's change matches its recorded flows.
- [x] 12–13. Order independence, fixed check order and a checkpoint round-trip with the module loaded (tests passed at once; kept as protection).
- [x] 14. `econlab-bench --accounting` runs `growth_village` with the module loaded (`growth_village_with_accounting`).
- [x] Review D1. An open claim cannot vanish: ending it, its creditor or its debtor (by any route to Ended) is refused.
- [x] Review D3. Claim positions change by end − start, from each claim's tick-start creditor, debtor and principal (one pass over the events).
- [x] Budget: median +3.4% at 300,000 people and within noise at 10,000 (`docs/benchmarks/after-44.md`).

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §4.3 and §8.5) found no endogenous business cycle in any scenario, and bakeries hire only 78% of the hours their capital could employ, because their cash runs out first. Credit that lets firms borrow through a cash shortfall is the report's candidate source of both cycles and recovery.

**Economist triage against ADR 0015 (2026-12-31, on the user's request):** needs-info, Critical, no blockers. Notes:

- "Change in net worth = saving" fails once real assets are valued; the correct form is saving plus revaluation.
- Some checks cannot fail by construction: one `principal` makes the claims row 0, and equity as a residual makes columns and "deposits = assets − equity" balance. The checks that can fail are the money row, claim well-formedness, state loaded from a checkpoint, and the flow rows.
- ADR 0015 leaves gaps: lending existing money has no owning ticket; the claim check has no owning module (here: 44's, with the claim type as a parameter); the issuer must be a parameter; and "debt never vanishes" means `business.rs` closing a debtor before 110 stops the run, which 109 inherits.
- Compare the budget with and without the module on one commit; before-44.md was measured at another commit.

**Master, 2026-12-31:** The economist proposed moving the flow matrix to a later ticket behind a kernel addition, on the view that a process cannot see the tick's transactions. It can: `World::events()` is public, `Tick` dereferences to `World`, and the events stay until `step_days` drops them after the tick (`crates/model/src/model.rs:158`). Each `Event` carries its kind, tick and changes. So the flow matrix stays in 44 with no kernel change. Caveat: a caller that never drains events makes the filter scan a growing list; 44's benchmark will show it.

**Master, 2027-01-01 (review outcome, for 109 and 110):**

- Ending the creditor of an open claim is refused too, not only the debtor: otherwise the claim vanishes with no recorded write-off (ADR 0015). So a lender's death stops the run until 110 moves claims to the heir before the death.
- Every change to `Ended` scans all living claims when `claim` is set. Free in `growth_village` (no claim type); 109 inherits it, and the ADR's reverse-reference index is the remedy if it shows.
- Under `fixed_money` the `money` row is exempt and `fixed_money` checks only changes, so an edited checkpoint holding more money is not caught. ADR 0015 leaves this level check to `fixed_money`; 109 should add it.
- `revaluation` is every change in the value of real assets (price and volume), so `saving` is net lending (Godley–Lavoie S − I). Splitting K·Δp from p·ΔK waits for a model that moves capital.
- In `growth_village` no worker holds labour at tick end, so capital counts 0 at the check (decision 5).
