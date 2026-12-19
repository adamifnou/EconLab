# 50: `varied-village` newcomers start with a realistic wage and price

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**SRS:** 4.3, 8.5, 17.2
**Test seams:** `examples/varied-village.json` through `crates/bench/tests/varied_village.rs` (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

In `examples/varied-village.json`, every household created during a run asks a wage of 1 and every new bakery posts a price of 1: the property defaults are 1, an artefact (report §2.5, §7.5). Give the defaults ranges like the starting ones (the flagship model used wage 60–90, price 120–180), so newcomers look like the agents already there.

## Acceptance criteria

- [ ] `household.wage` defaults to Between {60, 90} and `bakery.price` to Between {120, 180}. The file is in canonical form, and the starting groups keep 75 and 150.
- [ ] A 360-day run of the example, with ten persons about to turn 20 added in the test to starting households so that some leave home: every household and bakery created during the run starts within 60..=90 or 120..=180. Its starting value is the `before` of its first change to `wage` or `price` that tick, or else its end-of-tick value. At least one of each kind is observed.
- [ ] Changed fixtures (`tests/fixtures/varied-village-day-20.json`, experiment tests pinned on varied-village) are regenerated, with the reason recorded here. `docs/models/varied-village.md` is regenerated.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19).
   - The labour market serves the cheapest seller first (`market.rs:56-68`), so a newcomer asking 1 against 75 sells all its hours at 1/75 of the going rate.
   - A new bakery posting 1 sells below a unit labour cost of about 100 and climbs only about 1 a day. That manufactures early exits, which would impose the young-firm exit hazard ticket 42 pre-registers.
   - The ranges are centred on the starting values, ±20%, as in the flagship model.
   - Starting groups stay fixed because wage and price are state, not traits, and must stay out of the 30-year stationarity test.
   - Known limitation: the ranges lag a market that has drifted. In the deflated flagship, a newcomer asking 75 would sell nothing for about 76 days. Anchoring newcomers on the market is a later imitation behaviour (ticket 30, decision 4); tickets 39 and 41 should stop the collapse that makes it bite.

## Progress
