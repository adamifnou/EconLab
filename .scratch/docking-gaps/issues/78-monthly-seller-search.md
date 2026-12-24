# 78: Monthly seller search on the month's shortfall

**Status:** needs-triage
**Level:** Critical (randomness)
**Blocked by:** 64
**SRS:** 7.3, 9.2

## Goal

Ticket 40's and 64's seller searches run every market tick, and quantity search reads the previous tick's shortfall. Lengnick rewires once a month (p.107), on whether the household was constrained last month. With a 21-day month, ψ = 0.25 per tick is far above the paper's rate, and a per-tick ψ of 1 − 0.75^(1/21) is not the same rule.

Add a search period (for example `search_period`, a calendar period; search runs on its first tick) and make quantity search weight sellers by the shortfall summed over the previous period.

## Notes

- Raised by the economist in the review of 64 (2026-12-24).
- The top-up of links to closed sellers may still need to run daily. Decide at triage.

## Acceptance criteria

To be set at triage.
