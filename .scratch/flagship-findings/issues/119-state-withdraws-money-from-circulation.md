# 119: The state stops withdrawing money from circulation

**Status:** needs-triage
**Level:** Critical (money)
**Blocked by:** 114
**SRS:** 8.5

## Goal

`heir()` (`crates/mechanisms/src/business.rs:342-353`) sends a business's profits to the recipient for good once its owner household has closed. Estates without heirs also go to it (`population`). The state never spends.

- In variant G of ticket 114 at year 30, the state holds 1.7M–17.3M of about 31M money, over 40% on seeds 2, 8, 13, 14, 19 and 20.
- This is a leak from the money stock, so it is a defect. The rule must be chosen with the user: businesses pass to heir households, the recipient spends or becomes a holder of `issued_money`, or something else.

## Acceptance criteria (draft)

- [ ] Seeds 1–20, 30 years: the recipient's money stays at most 5% of all money. (5% is a placeholder for triage.)
- [ ] Seeds 1–20, 30 years: no run stops with an error, and ticket 113's wage threshold holds on day 10,800.
- [ ] Money and goods are conserved; the module's unit tests cover the chosen rule.

## Decisions

1. Raised by the economists' agreed plan (2026-12-30), approved by the user. Ticket 114 has no 30-year criterion until this is done.
