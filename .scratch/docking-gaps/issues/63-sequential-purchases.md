# 63: Sequential daily purchases with a stop threshold

**Status:** ready-for-agent
**Level:** Critical (transactions)
**Blocked by:** 40, 54
**SRS:** 9.1, 9.2, 7.3
**Test seams:** the market module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

`market.rs` pools buyers by price and rations. Lengnick's buyers instead shop around in person (pp.108–109). Each day a household visits its known sellers, from ticket 40, one at a time in random order. At each it buys what it can afford of what is in stock. It stops after n sellers, or once it has bought at least 95% of the day's plan. Unmet demand lapses. Shortages then arise from where people shop, not from a central auctioneer.

Build an opt-in market mode:

- **Daily plan.** The period's planned quantity is split over the period's ticks by cumulative rounding with one keyed phase draw (protocol §8.3, `share::split`).
- **Plan source.** The period's planned quantity is read from a named property. Ticket 41 supplies it for the docking.
- **Visits.** Buyers are served in keyed random order. Each visits its known sellers in a keyed shuffle, fresh per buyer per day, without replacement (protocol N4), at most n. An option allows visits with replacement (sensitivity run S7). It buys min(remaining, ⌊m / p⌋, stock), and the payment is p·q exactly.
- **Stop.** Stop when 100·bought ≥ s·planned (s = 95 for Lengnick), or after n visits.
- **Eating** (option). Goods bought are consumed at the end of the tick: removed from the buyer and recorded as consumption. Lengnick's households hold no goods (p.108). Without it, purchases pile up when `subsistence` is off. Added on the economist's triage of 41 (2026-12-20).
- **Records.** Per seller and tick, in a named property: units requested after the buyer's affordability cap, including those it could not supply (protocol A2). Per buyer and seller: the shortfall. Tickets 39 (d_old) and 64 read these.

## Acceptance criteria

- [ ] Plan 10, sellers with stock 4, 4 and 10 visited in that order, s = 95: the buyer gets 4, 4, 2 and stops.
- [ ] With s = 95 and plan 20, a buyer who gets 19 from the first seller stops there; one who gets 18 visits the next.
- [ ] A buyer with money for 3 units requests 3, and the record says 3.
- [ ] Unmet demand lapses at the end of the tick.
- [ ] With the eating option, a buyer holds no goods after the tick, and goods are conserved once consumption is counted.
- [ ] Every buyer's mean position in the order is uniform within a binomial interval.
- [ ] Goods and money are conserved and runs are deterministic. Existing market fixtures are unchanged.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 8 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). Add a plan-scale parameter for 41's Q16 plan (as 70's `plan_scale`). Which of 63 and 66 supplies last month's demand d_old to 39 is for the economist to rule before 63 starts.
4. Ruled by the economist (2026-12-24): 63 writes each seller's units requested this tick (after the affordability cap, unmet included) to a named property, overwritten each tick. 66 sums it into the month's d_old (speed 100%, `every: month`, `at: start`). 63 does not total by period.

## Progress

- [x] 1. AC1: opt-in mode (`visits`, `plan`, `plan_scale`, `plan_period`, `stop_percent` on `adjusting_prices`); a buyer visits shuffled known sellers and stops at the plan.
- [x] 2–3. AC2 stop threshold and the cap of n visits (tests passed at once; kept).
- [x] 4. AC3: `requested` seller record, after the affordability cap, unmet included, overwritten each tick.
- [x] 5. `shortfall` link record: ask minus got per buyer and seller, overwritten each tick.
- [x] 6. Daily plan split over `plan_period` with `plan_scale` and one keyed phase draw per household per period (generic kernel `Tick::random_at`).
- [x] 7. AC4: unmet demand lapses (test passed at once; kept).
- [x] 8. `replacement`: visits drawn with replacement (sensitivity S7).
- [x] 9. AC5: `eat` removes the goods bought that day in a `consume` event right after the trades (allocation phase, not a separate process: processes keep no state).
- [x] 10–12. AC6 uniform order and fresh per-buyer shuffle; AC7 conservation and determinism with every option; install refusals (tests passed at once; kept).
- [x] Review: stronger phase, per-buyer shuffle and mean-position tests; refuse plan options without `visits` and `requested` naming a property the module sets.
