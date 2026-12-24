# 64: Seller search variants: price search and quantity search

**Status:** resolved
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

- [x] A household with shortfalls 3 and 1 picks the first seller 3/4 of the time, within a binomial interval.
- [x] With ψ = 0 nothing changes. A household whose sellers all supplied what it requested never rewires, even if its plan went unmet for lack of money.
- [x] Price search with ξ = 1: an unknown seller at 99 replaces a known one at 100. At 99.5 (as 995 against 1,000) it does not.
- [x] The replacement is never a seller already known, and is drawn in proportion to the property, within a binomial interval.
- [x] The count of known sellers stays constant.
- [x] Runs are deterministic. Without the option, ticket 40's fixtures are unchanged.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 7 and N13 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. Interface, set by the Master at delivery (2026-12-24). All new parameters of `adjusting_prices` default to null, so existing manifests do not change.
   - `price_search_ppm` (0 to 1,000,000; needs `link`): ψ_Price. When set, it replaces ticket 40's switch step: with this chance (ticket 55 `chance`, out of 1,000,000), the household draws one known link uniformly and one unknown active seller in proportion to `search_weight`, and moves the link if 100·p_new ≤ (100 − `switch_percent`)·p_old. Refused together with `switch_ppm`.
   - `switch_percent` (0 to 100, 0 if absent; needs `price_search_ppm`): ξ.
   - `quantity_search_ppm` (0 to 1,000,000; needs `shortfall`): ψ_Quant. Reads the link `shortfall` record as it stands before the day's market (the previous tick's record), only on links whose seller is active and was not rewritten earlier the same tick.
   - `search_weight` (optional, a whole-number producer property, 0 or more; needs `price_search_ppm` or `quantity_search_ppm`): the weight of the proportional draws. Absent: uniform.
   - `uniform_replacement` (true or false; needs `quantity_search_ppm`): quantity search's replacement is drawn uniformly even with `search_weight` (S10).
   - `fallbacks` (optional, a mutable whole-number household property; needs `search_weight`): increased by 1 each time a weighted draw falls back to uniform because every weight is 0 (N5).
   - Order within a tick: top-up, price search, quantity search. Draws are keyed by household on the stream `search`, on splits distinct from ticket 40's, so the order of households does not matter.
   - Search runs every tick the market runs, as ticket 40's does. A monthly cadence for Lengnick is out of scope here.

## Progress

- Quantity search: picks a link in proportion to the previous tick's shortfall and, with chance `quantity_search_ppm`, moves it to an unknown seller (uniform replacement for now).
- Chance 0, or plans cut only by money, never rewire (test only; already held).
- `search_weight`: the replacement is drawn among unknown sellers in proportion to a producer property (§8.6 walk, seller-id order), uniform if every weight is 0.
- `fallbacks`: each weighted draw that falls back to uniform adds 1 to the household's counter (N5), only when the household drops a seller (chance drawn first).
- `uniform_replacement` (S10): the replacement is uniform despite `search_weight`, with no fallback counted.
- Price search: with chance `price_search_ppm` (drawn first), one known link and one unknown seller (uniform); the link moves if 100·p_new ≤ (100 − `switch_percent`)·p_old. Replaces ticket 40's switch step.
- Price search draws its unknown seller by `search_weight` too, with the same fallback and count.
- Install refuses inconsistent options, including `switch_ppm` with `price_search_ppm`, and `fallbacks` naming a property the module sets.
- Review: guards on links rewritten the same tick and links reused from closed sellers are tested; refactor into one commit helper.

## Comments

**Economist, review of 63 (2026-12-24):** with `replacement` (S7), asks and shortfalls add up over repeat visits to a seller, so a seller's `shortfall` can exceed the plan (plan 10, stock 3, visited twice: requested 17, shortfall 14). Decide whether N13's weights should use this. Also, the service order is a Fisher–Yates shuffle of positions (from 40), not §8.9's sort by each entity's keyed draw: unbiased, but a place depends on the population.

**Master, after review (2026-12-24):** monthly cadence and the month's summed shortfall moved to ticket 78. N14 added to the protocol's N table, with the S7 caveat on repeat visits.
