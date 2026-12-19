# 45: A state that taxes, transfers and spends

**Status:** needs-info
**Level:** Critical
**Blocked by:** none
**SRS:** 6.1, 10.1, 10.2, 10.4, 2.3 ("agent decisions from institutional policies")
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

An institution module that collects taxes and pays transfers, so a model can have pensions, unemployment benefit or a basic income, and the state stops being a sink. Today the state inherits heirless estates and ownerless dividends and never spends: its share of money climbs to 24% in 30 years, and the 21% of households with no worker sit at 99% hunger (flagship report §4.3, §4.4).

**Needs the user:** which taxes (income, wealth, sales), which transfers (pension by age, benefit when unemployed, equal per household), whether the budget must balance each period or may run a balance, and what the state does with money it holds beyond its target.

## Acceptance criteria

- [ ] Every tax and transfer is a kernel transaction; money is conserved and runs are deterministic.
- [ ] A tax never takes more than an agent holds; a transfer never pays more than the state holds.
- [ ] With taxes and transfers at zero, a model runs exactly as today.
- [ ] Direction: on the flagship model, a pension to households with no worker lowers their hunger against a paired baseline (one-sided paired test, p < 0.01, 24 seeds).
- [ ] The module declares the Institutions category and its SRS 7.2 description.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.

## Progress
