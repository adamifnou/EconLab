# 121: New households start with a price expectation

**Status:** needs-triage
**Level:** to set at triage
**Blocked by:** 114 (its report)
**SRS:** 8.5

## Goal

New households have `mean_price` 0 until the month turns. So they plan 0 and buy no bread for up to 29 days, and under ticket 116 they cannot found a business. A candidate behavioural fix, in `population`: copy the parent household's value (information passed within the family).

## Decisions

1. Raised by the economists' agreed plan (2026-12-30), approved by the user. Open it only if ticket 114's report shows material `unpriced` counts or unmet need in households' first month.
