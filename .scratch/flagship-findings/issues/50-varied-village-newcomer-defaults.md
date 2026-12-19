# 50: `varied-village` newcomers start with a realistic wage and price

**Status:** needs-triage
**Level:** Standard
**Blocked by:** none
**SRS:** 4.2, 8.5
**Test seams:** `examples/varied-village.json` through `crates/bench/tests/varied_village.rs` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

In `examples/varied-village.json`, every household created during a run asks a wage of 1 and every new bakery posts a price of 1: the property defaults are 1, an artefact (report §2.5, §7.5). Give the defaults ranges like the starting ones (the flagship model used wage 60–90, price 120–180), so newcomers look like the agents already there.

## Acceptance criteria

- [ ] A household or bakery created during a run draws its wage or price from the same range as the starting agents.
- [ ] The example's existing bench checks still pass, or are updated with the reason recorded here.
- [ ] `docs/models/varied-village.md` is regenerated.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.

## Progress
