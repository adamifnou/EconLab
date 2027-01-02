# 110: Insolvency and debt resolution

**Status:** needs-info
**Level:** Critical
**Blocked by:** 109, 123 (46 resolved)
**SRS:** 6.5, 8.5
**Test seams:** to agree at triage

## Goal

A business that cannot pay its debts closes, and its creditors are paid before its heir (SRS 6.5). Without this, debt carries no downside risk. Closes Phase 3's insolvency item.

## Acceptance criteria

To write at triage.

## Notes from 123

- `pledged` never falls while a claim is open (123, Decision 7), so after wear or transformation it can exceed the units the debtor holds. Resolution should seize at most min(`pledged`, held).
