# 45: A state that taxes, transfers and spends

**Status:** ready-for-agent
**Level:** Critical (money)
**Blocked by:** none (48, resolved, supplied the filtered, window-summed metrics for the direction test). Not 41: the helicopter scenarios show transfers to households with no worker cut hunger even under satiated demand (report §4.5).
**SRS:** 10.1, 10.2, 10.3, 2.3, 3.2, 7.3, 15.2, 17.2
**Test seams:** module `fiscal` through `step_days` in `crates/mechanisms/tests/`; direction tests through `Experiment::from_text` and `run` in `crates/experiment/tests/`, on a fixture copy of `docs/research/2026-12-19-flagship/model.json`; `check:kernel-deps` (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

An institution module that collects taxes and pays transfers, so a model can have pensions, unemployment benefit or a basic income, and the state stops being a sink. Today the state inherits heirless estates and ownerless dividends and never spends: its share of money climbs to 24% in 30 years, and the 21% of households with no worker sit at 99% hunger (flagship report §4.3, §4.4).

Design, settled:

- Module `fiscal`, category Institutions. One process runs in phase `policy` on the last tick of each `every` period, as `business` does. Tax comes first, then transfers, so revenue is paid out in the same period.
- Parameters:
  - `state`: a type with exactly one active entity.
  - `money`: the money property.
  - `taxed`: the type that pays tax.
  - `tax`: basis points of the base per period, 0–10,000, default 0.
  - `exempt`: at least 0, default 0.
  - `paid`: the type that receives transfers.
  - `eligible`: an optional own whole-number property of `paid`.
  - `eligible_at_most`: default 0.
  - `reserve`: at least 0, default 0.
  - `at_most`: cap per agent per period, default null (no cap).
  - `every`: the period.
  - `announced`: a tick, default 1.
  - `effective`: a tick, default `announced`; refused if earlier than `announced`.
- Tax: base_i = max(0, money_i − exempt), and T = floor(tax × Σ base / 10,000). T is split in proportion to base by `share::split` (stream `tax`), so each agent pays its exact share rounded up or down by chance and never more than its base.
- Transfers: A = max(0, state money − reserve), capped at n × `at_most`. A is split equally among eligible agents by `share::split` (stream `transfer`), as `issued_money` does. With no `eligible` property, everyone is eligible (basic income); `eligible` = `hours`, at most 0, gives a pension to households with no worker.
- Nothing happens before `effective`. Agents do not read announcements yet.

## Acceptance criteria

- [ ] Holdings 11,000 and 3,000, exempt 1,000, tax 100: they pay exactly 100 and 20. Bases 150 and 50, tax 100: T = 2. Over 10,000 periods the first pays a mean of 1.5, within its 99.9% binomial interval.
- [ ] State holds 10,120, reserve 0, 7 eligible: five receive 1,446 and two 1,445, and the state keeps 0. Over 7,000 periods each agent's count of extra units lies within its 99.9% binomial interval around 5/7.
- [ ] Money total is unchanged each tick. No holding goes below 0. Runs are deterministic, and checkpoint and resume match an uninterrupted run.
- [ ] Nothing happens before `effective`. `effective` < `announced` is refused, and so is anything other than exactly one active state.
- [ ] With tax 0 and `at_most` 0, the flagship fixture runs identically to the same model without the module (summaries equal).
- [ ] Direction test on the flagship fixture, seeds 1–24, 360 days, `every` 30:
  - Scenario `pension`: tax 500 per month on households, exempt 0; transfers monthly to households with `hours` at most 0; reserve 0.
  - Baseline: tax 0, `at_most` 0.
  - Hunger of households with no worker is Σ unmet ÷ Σ need_today over households with `hours` at most 0, days 181–360. It is lower in at least 19 of 24 seeds (one-sided sign test, p = 0.0033).
  - The same holds for hunger over all households.
- [ ] The descriptor is complete. `docs/creating-worlds.md` gets a section with a doctested example. The kernel is unchanged.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19).
   - **Balance tax, not income tax.** The leak is idle balances held by satiated agents (report §5), and a balance tax reads only the agent's own state. An income tax needs per-agent income, which no property records, so it waits for ticket 44's income accounts (SRS 6.1). Unemployment benefit needs a property that records unsold hours, so it is deferred too.
   - **Pass-through budget.** Without debt the state cannot run a deficit, and money held above its reserve is exactly the sink this ticket closes. A cap leaves money idle by the modeller's choice.
   - **Rounding.** `share::split` gives rounding that is unbiased per agent.
   - **Policy values** are scenario settings, not ticket questions.

## Progress

- [x] 1. Balance tax above the exemption, exact case (module `fiscal` registered; full parameter list declared).
- [x] 2. Tax rounding by chance: mean 1.5 over 10,000 periods (passed at once; kept as protection).
- [x] 3. Equal transfers of the state's money via `share::split` (stream `transfer`), with the `at_most` cap.
- [x] 4. `eligible`/`eligible_at_most`, `reserve`, `at_most` cap; refusal of an unusable `eligible`.
- [x] 5. Nothing before `effective` (defaults to `announced`, default 1); `effective` < `announced` refused; exactly one active state.
- [x] 6. Conservation each tick, no negative holding, determinism, checkpoint mid-period (passed at once; kept as protection).
- [x] 7. Flagship fixture with tax 0 and `at_most` 0 runs identically to the model without the module (passed at once; kept).
