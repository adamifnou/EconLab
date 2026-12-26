# 83: Order within a month: plan after this month's prices and search

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 82
**SRS:** 7.3, 9.2
**Test seams:** to be set at triage
**Test command:** `cargo test`

## Goal

Found by the economist at ticket 82's triage (2026-12-27). Lengnick's household plans its consumption after firms set this month's prices and after the month's seller search (protocol §2.2, A10). In EconLab, `mean_price` runs in phase `information` (`mean_price.rs:65`), which comes before `inventory_pricing` (planning) and seller search (allocation). So households plan on last month's prices and sellers.

Either let the seller search and the mean price run after month-start pricing (for example, search moved out of the allocation step, or `mean_price` given a later phase), or amend the protocol and log a deviation. The economist recommends the fix.

## Acceptance criteria

- [ ] On a month's first tick, a household's planned consumption uses the prices set that tick and the sellers after that tick's search. Tested on a small world.
- [ ] Or: the protocol is amended and the deviation logged, with the user's approval.

## Decisions

1. Drafted by the Master from the economist's triage of ticket 82 (2026-12-27).

## Progress

## Comments
