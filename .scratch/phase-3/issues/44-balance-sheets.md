# 44: Balance sheets with debt, checked as a stock-flow consistent matrix

**Status:** needs-info
**Level:** Critical
**Blocked by:** 108 (the accounting ADR; 27 resolved)
**SRS:** 6.1, 6.4, 16.1, AC-03, 3.2
**Test seams:** the accounting module through `step_days` in `crates/mechanisms/tests/`; `check:kernel-deps` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

An optional accounting module, outside the kernel. Every claim is one entity's asset and another's liability. Each tick, the balance-sheet and transaction-flow matrices are checked exactly (Godley and Lavoie 2007). This unblocks banks, loans, interest, insolvency and taxes, to be split into later tickets.

**Needs the user:** the Phase 3 accounting ADR.

## Acceptance criteria

- [ ] A loan of 1,000: the lender has −1,000 money and +1,000 claim, the borrower +1,000 money and +1,000 liability, and their combined net worth is unchanged.
- [ ] Every instrument row sums to 0 each tick, and flow rows and columns sum to 0; a failure stops the step and names the instrument.
- [ ] The change in net worth equals saving.
- [ ] Without the module, everything runs as before (AC-13).
- [ ] The kernel is unchanged.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. The user (2026-12-23): the Phase 3 accounting ADR is drafted after the docking (ticket 43), not before.

## Progress

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §4.3 and §8.5) found no endogenous business cycle in any scenario, and bakeries hire only 78% of the hours their capital could employ, because their cash runs out first. Credit that lets firms borrow through a cash shortfall is the report's candidate source of both cycles and recovery.
