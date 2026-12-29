# 109: Loans and interest, created by a bank

**Status:** needs-info
**Level:** Critical
**Blocked by:** 44, 108
**SRS:** 6.1, 6.4, 8.3, 16.1
**Test seams:** to agree at triage (Master's proposal: a bank module through `step_days` in `crates/mechanisms/tests/`)

## Goal

A firm short of cash can borrow from a bank. A new loan creates a matching deposit, the only place money is created, and repayment destroys it. Interest is paid each period.

Why (economist, 2026-12-29): in the flagship study, bakeries hire only 78% of the hours their capital could use, because cash runs out first, and there is no business cycle without a shock. Credit is the candidate cause, so booms and busts (pattern 2) can then emerge rather than be imposed.

## Acceptance criteria

To write at triage, after the ADR (108). At least: stock-flow consistency holds every tick (44's check); without the module, everything runs as before.
