# 41: Households plan spending from their money and the prices they know

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 54, 55, 68 (37 and 38 are resolved)
**SRS:** 7.2, 7.4, 6.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Households plan spending from their money and the prices they know. Saving emerges as money not spent. The first rule is Lengnick's (eq 12, p.108), one parameterisation of a general rule:

- **Plan.** Once a period (`every`, `at` from ticket 54), each household computes z = m / P, with P read from a named property (ticket 68 supplies the mean price of its known sellers). Its planned real consumption for the period is c = min(z^α, z), with α a ratio parameter (9/10 for Lengnick). z^α uses ticket 55's `pow_ratio`. For z < 1 the cap gives c = z, so no power is needed.
- **Output.** c is written to a named planned-spending property, in milli-goods with 16 fraction bits (protocol §8.1–8.2). Markets read it as demand: ticket 63 reads it as its plan, and the existing market reads it in place of `need`.
- **Need.** The plan is never capped by `need`. With this rule on, a household's demand comes from the plan alone, so `subsistence` is not required. A cap would reproduce the satiated-demand leak found in the flagship study.
- **Later options**, not in this ticket: a buffer-stock rule (Deaton 1991; Carroll 1997), and cutting spending faster than raising it.

## Acceptance criteria

- [ ] m = 100,000, P = 1,000 per good (z = 100 goods), α = 9/10: c is 63.096 goods, within one milli-good (100^0.9 = 63.0957).
- [ ] z = 0.5 goods gives c = 0.5 goods. z = 1 good gives c = 1 good.
- [ ] The plan is never capped by `need`: a household with need 1 and z = 100 still plans 63.096 goods. A manifest without `subsistence` runs.
- [ ] Spending never exceeds money held: the planned cost c·P is at most m.
- [ ] Direction test: a higher α raises the share of household money spent per period. Paired one-sided test, p < 0.01, 50 seeds.
- [ ] Money is conserved and runs are deterministic. Without the rule, existing fixtures are unchanged. The description is complete.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

2. **The user's decision (2026-12-20):** follow the economist's recommendation. The first rule is Lengnick's, c = min((m/P)^α, m/P), with a buffer-stock rule as a later option. The rule writes a planned-spending property that the market reads in place of `need`, never capped by it. P comes from ticket 68.

## Progress

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §5 and §8.1) names satiated demand as the root leak. Demand is capped at need plus reserve (`subsistence.rs:84`), so income above need is saved forever. In the long run the top 10% of households hold 98.7% of household money, and the economy sits in a demand trap. This makes the ticket the first modelling priority. It also bears on the open question of how spending combines with `need`: spending capped by need reproduces the leak.

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Still needs the user's decision on how spending combines with need. For docking, need must be switchable off: Lengnick's consumption is c = min((m/P)^0.9, m/P) with no need (p.108).

**Master, 2026-12-20 (economist's ordering review):** Recommended answer to the open question: Lengnick's c = min((m/P)^α, m/P) as the first rule, with buffer-stock as a later option. The rule writes a planned-spending property that the market reads instead of `need`, never capped by it, because a cap reproduces the satiated-demand leak. P comes from ticket 68, not from this ticket. Blocked also by 54 and 55 (x^α).
