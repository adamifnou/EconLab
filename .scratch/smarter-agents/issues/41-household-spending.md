# 41: Households budget spending from money and income history

**Status:** needs-info
**Level:** Critical
**Blocked by:** 37, 38, 54, 55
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

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §5 and §8.1) names satiated demand as the root leak. Demand is capped at need plus reserve (`subsistence.rs:84`), so income above need is saved forever. In the long run the top 10% of households hold 98.7% of household money, and the economy sits in a demand trap. This makes the ticket the first modelling priority. It also bears on the open question of how spending combines with `need`: spending capped by need reproduces the leak.

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Still needs the user's decision on how spending combines with need. For docking, need must be switchable off: Lengnick's consumption is c = min((m/P)^0.9, m/P) with no need (p.108).

**Master, 2026-12-20 (economist's ordering review):** Recommended answer to the open question: Lengnick's c = min((m/P)^α, m/P) as the first rule, with buffer-stock as a later option. The rule writes a planned-spending property that the market reads instead of `need`, never capped by it, because a cap reproduces the satiated-demand leak. P comes from ticket 68, not from this ticket. Blocked also by 54 and 55 (x^α).
