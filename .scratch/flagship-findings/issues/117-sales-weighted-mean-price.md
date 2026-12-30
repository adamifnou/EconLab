# 117: Sales-weighted mean price (deferred)

**Status:** needs-triage
**Level:** Critical (if reopened)
**Blocked by:** 114
**SRS:** 8.5

## Goal

Proposed during ticket 114's diagnosis: weight `mean_price` by each seller's sales, so households expect the price actually paid rather than an unweighted mean that price-1 bakeries drag down.

## Decisions

1. Deferred by the economists' agreed plan (2026-12-30), approved by the user. Expected not needed: ticket 116's entry price should keep the unweighted mean in line. To be confirmed by ticket 114's band test.
2. Sales weighting departs from Lengnick eq 11 (an unweighted mean over known sellers) and needs global sales information. If 114 fails the band, reopen it as each household's own average paid price, not a sales weight.
