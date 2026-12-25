# 41: Households plan spending from their money and the prices they know

**Status:** resolved
**Level:** Critical
**Blocked by:** 54, 55 (37 and 38 are resolved; 68 and 71 supply P)
**SRS:** 7.2, 7.4, 6.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Households plan spending from their money and the prices they know. Saving emerges as money not spent. The first rule is Lengnick's (eq 12, p.108), one parameterisation of a general rule:

- **Plan.** Once a period (`every`, `at` from ticket 54), each household computes z = m / P, with P read from a named property (ticket 68 supplies the mean price of its known sellers). Its planned real consumption for the period is c = min(z^α, z), with α a ratio parameter (9/10 for Lengnick). z^α uses ticket 55's `pow_ratio`. For z < 1 the cap gives c = z, so no power is needed.
- **Output.** c is written to a named planned-spending property. Its scale (sub-units per good) and the scale of P are parameters, not hard-coded. The docking uses milli-goods with 16 fraction bits (protocol §8.1–8.2).
- **Units.** α is not neutral to the size of the good unit, since the share spent is z^(α−1) with z in goods (protocol A11). The description says so. Ticket 63 reads it as its plan. The existing `market` and `posted_prices` cannot: they read the daily whole-number `wanted` and `household_demand` that `subsistence` writes.
- **Need.** The plan is never capped by `need`. With this rule on, a household's demand comes from the plan alone, so `subsistence` is not required. A cap would reproduce the satiated-demand leak found in the flagship study.
- **Later options**, not in this ticket: a buffer-stock rule (Deaton 1991; Carroll 1997), and cutting spending faster than raising it.

## Acceptance criteria

- [x] In §8.1 units, m = 10¹¹ nanos and P = 10⁶ nanos per milli-good (z = 100 goods), α = 9/10: c = 63,095.7 milli-goods (100^0.9 = 63.0957), within 10⁻⁹ relative plus 1 Q16 unit (§8.2).
- [x] z = 0.5 goods gives c = 0.5 goods. z = 1 good gives c = 1 good.
- [x] The plan is never capped by `need`: a household with need 1 and z = 100 still plans 63.096 goods. A manifest without `subsistence` runs.
- [x] Spending never exceeds money held: the planned cost c·P is at most m.
- [x] For z > 1, a higher α gives a higher plan: α = 9/10 plans more than α = 8/10 at z = 100.
- [x] z above 2²⁰ goods stops the run with an error, not a wrong value or a panic.
- [x] P ≤ 0 gives a plan of 0, and each such case is counted.
- [x] Money is conserved and runs are deterministic. Without the rule, existing fixtures are unchanged. The description is complete.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

2. **The user's decision (2026-12-20):** follow the economist's recommendation. The first rule is Lengnick's, c = min((m/P)^α, m/P), with a buffer-stock rule as a later option. The rule writes a planned-spending property that the market reads in place of `need`, never capped by it. P comes from ticket 68.
3. Triaged and approved by the economist on the user's delegation (2026-12-20), with its changes applied: only ticket 63 reads the plan, the example is in §8.1 units, a fixed direction check replaces the 50-seed test, and eating bought goods goes to 63.

## Progress

- [x] 1. AC1: new module `planned_spending` (Behavior; parameters agent, money, price, plan, unpriced, every, at, alpha_num/den, price_unit, plan_unit) plans 100^0.9 goods from z = 100.
- [x] 2–10. z ≤ 1 gives z; need ignored; cost ≤ money (exact grid); higher α plans more; z > 2^20 stops the run; P ≤ 0 plans 0 and counts; once per period at `at`; install refusals; deterministic, money unchanged. All passed at once against the rule from step 1; the Master mutation-checked each branch (the z cap of spec 8.2 step 6 is not reachable at test resolutions; AC4 guards it).
- [x] Review: description's market plan scale corrected to 65536·plan_unit/k (65536 in the docking); cost grid at α = 1; price-type and exact parameter refusals; units other than 1000. Seams confirmed by the Master: all through `step_days` in `crates/mechanisms/tests/`; the direction check is Decision 3's fixed check there, not in `crates/experiment`. Reviewer, economist and VERIFY QA passed.

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §5 and §8.1) names satiated demand as the root leak. Demand is capped at need plus reserve (`subsistence.rs:84`), so income above need is saved forever. In the long run the top 10% of households hold 98.7% of household money, and the economy sits in a demand trap. This makes the ticket the first modelling priority. It also bears on the open question of how spending combines with `need`: spending capped by need reproduces the leak.

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Still needs the user's decision on how spending combines with need. For docking, need must be switchable off: Lengnick's consumption is c = min((m/P)^0.9, m/P) with no need (p.108).

**Master, 2026-12-20 (economist's ordering review):** Recommended answer to the open question: Lengnick's c = min((m/P)^α, m/P) as the first rule, with buffer-stock as a later option. The rule writes a planned-spending property that the market reads instead of `need`, never capped by it, because a cap reproduces the satiated-demand leak. P comes from ticket 68, not from this ticket. Blocked also by 54 and 55 (x^α).

**Economist, review of 63 (2026-12-24):** 63 splits the plan over the period assuming it is set on the period's first tick and held constant. Run this rule with `at: start`; with `at: end` the plan changes on the last day of a split period and that month is off by up to about one unit.

**Economist, review of 41 (2026-12-26), non-blocking notes for the docking manifest:**
- `at` defaults to `end`, like every period module; with ticket 63 set `at: start`.
- 63's daily split can round the month's purchases up to ⌈c⌉, so purchases can exceed money by one milli-good's price; 63's market must cap purchases at money held.
- `inventory_pricing` changes prices in `planning`, after `mean_price` reads them in `information`, so P is the previous price. Check the order against Lengnick §2.2 when the docking manifest is assembled.
