# 35: `double_auction` module with zero-intelligence order rules

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 34
**SRS:** 9.1, 9.2, 3.2, 5.2, 16.3, 17.2, AC-08
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; `check:kernel-deps` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

One tick is one trading period. Traders are drawn by keyed random. The order rule (`zi_constrained` or `zi_unconstrained`) is a market-profile stage (SRS 9.2), with price bounds as parameters. Units are a resource that moves from seller to buyer; payment goes through the money interface. Each trade is an event, and realised surplus is a property. Built exactly to ticket 34's protocol.

## Acceptance criteria

- [ ] A worked 2×2 market matches a hand table.
- [ ] ZI-C never trades at a loss over 10,000 periods, while ZI-U can.
- [ ] Every order lies within its rule's range.
- [ ] Units and money are conserved every tick.
- [ ] Each trader's selection frequency lies within its 99.9% binomial interval.
- [ ] Runs are deterministic.
- [ ] It runs with no household or production modules; the kernel is unchanged.
- [ ] The manifest can express the paper's schedules; an ADR decides how values per unit are represented.
- [ ] The module's descriptor (ticket 33) is complete.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress

## Comments

**Economist, re-triage of ticket 34 against the paper (2026-12-19):** Give buyers enough money (at least 200 per unit) that payment never binds; otherwise the money interface quietly turns ZI-U into ZI-C. Take the trading rules (improvement rule A2, who submits next A4, period end A5) from ticket 34's protocol.
