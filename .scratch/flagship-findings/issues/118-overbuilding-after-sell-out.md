# 118: Overbuilding collapse after a sell-out

**Status:** needs-triage
**Level:** Critical (changes `business`, which moves money)
**Blocked by:** none (does not block 114)
**SRS:** 8.5, 17.2

## Goal

On develop, seed 14 of `examples/varied-village.json` ends the year with one bakery at price 1, 71,334 loaves unsold and a median wage of 1. Ticket 113's diagnosis traced overbuilding to the rule that hires 125% after a sell-out (`crates/mechanisms/src/business.rs:224-232`).

## Decisions

1. Raised by the economists' agreed plan (2026-12-30), approved by the user. Recheck after ticket 114: no collapse appeared in the plan variants G or G22 (seeds 1–20, one year). If the collapse is gone, close it; otherwise triage with acceptance criteria and test seams.
