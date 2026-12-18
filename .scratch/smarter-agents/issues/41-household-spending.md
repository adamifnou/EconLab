# 41: Households budget spending from money and income history

**Status:** needs-info
**Level:** Critical
**Blocked by:** 37, 38
**SRS:** 7.2, 7.4, 6.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Households plan spending from their money and expected income. Lengnick's rule is one parameterisation; a buffer-stock rule (Deaton 1991; Carroll 1997) is another. Saving emerges as income minus spending, and households can cut spending faster than they raise it.

**Needs the user:** which spending rule(s), and how spending combines with the existing `need`.

## Acceptance criteria

- [ ] Spending never exceeds money held.
- [ ] A higher buffer target raises mean money holdings and lowers consumption volatility (paired test).
- [ ] Money is conserved.
- [ ] How it combines with `need` follows the user's decision, recorded here.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
