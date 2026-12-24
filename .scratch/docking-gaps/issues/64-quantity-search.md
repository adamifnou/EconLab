# 64: Seller search variants: price search and quantity search

**Status:** ready-for-agent
**Level:** Critical (randomness)
**Blocked by:** 40, 55, 63
**SRS:** 7.3, 9.2
**Test seams:** ticket 40's search module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Ticket 40 samples k sellers and switches on a price gap. Lengnick rewires one link at a time, each period, in two ways (p.107). Add both as options on ticket 40's search.

**Price search.** With probability ψ_Price, a household compares one random known seller with one unknown seller, drawn in proportion to a named property (employees, for Lengnick). It switches if 100·p_new ≤ (100 − ξ)·p_old, with ξ a whole percentage (protocol §8.7). At most one link changes per period this way.

**Quantity search.** A household that was constrained last period picks one of the sellers that fell short, with probability proportional to its shortfall. With probability ψ_Quant it drops that seller and links a new one. People stop going to shops that are often out of stock.

**Constrained** means that at least one seller supplied less than the household requested of it, after the affordability cap (ticket 63's record). Shortfall = requested − supplied at that seller. A plan left unmet only for lack of money does not count. The paper ties the rule to being restricted by a firm. This reading is added to the protocol as amendment N14.

- **Pick.** Draw a seller in proportion to last period's shortfall (ticket 63's record), using exact integer weights (protocol §8.6).
- **Drop.** With probability ψ (ticket 55 `chance`), unlink it.
- **Replace.** Link a seller the household does not know, drawn in proportion to a named property (employees, for Lengnick; protocol N13). If every weight is 0, fall back to a uniform draw and count the event (N5). A uniform option exists for the S10 sensitivity run.

## Acceptance criteria

- [ ] A household with shortfalls 3 and 1 picks the first seller 3/4 of the time, within a binomial interval.
- [ ] With ψ = 0 nothing changes. A household whose sellers all supplied what it requested never rewires, even if its plan went unmet for lack of money.
- [ ] Price search with ξ = 1: an unknown seller at 99 replaces a known one at 100. At 99.5 (as 995 against 1,000) it does not.
- [ ] The replacement is never a seller already known, and is drawn in proportion to the property, within a binomial interval.
- [ ] The count of known sellers stays constant.
- [ ] Runs are deterministic. Without the option, ticket 40's fixtures are unchanged.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 7 and N13 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

## Progress

## Comments

**Economist, review of 63 (2026-12-24):** with `replacement` (S7), asks and shortfalls add up over repeat visits to a seller, so a seller's `shortfall` can exceed the plan (plan 10, stock 3, visited twice: requested 17, shortfall 14). Decide whether N13's weights should use this. Also, the service order is a Fisher–Yates shuffle of positions (from 40), not §8.9's sort by each entity's keyed draw: unbiased, but a place depends on the population.
