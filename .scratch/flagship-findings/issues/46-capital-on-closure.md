# 46: A closing business sells its capital instead of losing it to the state

**Status:** needs-triage
**Level:** Critical
**Blocked by:** none
**SRS:** 4.6, 8.2, 8.5, AC-19
**Test seams:** `business` through `step_days` in `crates/mechanisms/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Today a closed bakery's capital goes to the state, which never uses it: by year 30, 91% of all capital in the flagship model is stranded (report §4.3). Instead, a closing business offers its capital to the other businesses (and to newcomers founding one) at a price, and only what nobody buys goes to the state. The pricing rule (fixed share of replacement cost, or an auction among buyers with cash) is decided at triage.

## Acceptance criteria

- [ ] Capital and money are conserved through every sale; runs are deterministic.
- [ ] A buyer never pays more than it holds.
- [ ] With the sale switched off, `business` behaves exactly as today.
- [ ] Direction: on the flagship model, stranded capital falls and active capital rises against a paired baseline.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.

## Progress
