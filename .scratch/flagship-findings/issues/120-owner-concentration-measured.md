# 120: Owner concentration, measured before any fix

**Status:** needs-triage
**Level:** to set at triage (measurement and docs first)
**Blocked by:** 119
**SRS:** 17.2

## Goal

Owners receive all money above hiring × `keep_per_hour` (`pay()` in `crates/mechanisms/src/business.rs`). In variant G of ticket 114, one household holds 19–29% of all money on seeds 16–18 at year 30. That follows from the model's own assumptions, so it is not yet a defect.

## Acceptance criteria

- [ ] `docs/models/varied-village.md` reports the top 1% and top 10% money shares at years 1 and 30 (seeds 1–20, median and range), next to published wealth-share data, with the source cited.
- [ ] The economist triages it: a finding, or a defect with a fix ticket.

## Decisions

1. Raised by the economists' agreed plan (2026-12-30), approved by the user. Kept separate from ticket 119 because 119 will probably push concentration up.
