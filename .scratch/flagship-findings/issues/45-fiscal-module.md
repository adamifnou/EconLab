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
  - Hunger over all households, days 181–360, is higher in at most 18 of 24 seeds: the pension does not significantly raise it (a rise in 19 or more would be significant at p = 0.0033). It need not fall in year one: households with no worker are about 1% of need there, so the aggregate is workers' hunger, which a balance tax on workers does not sign.
- [ ] The descriptor is complete. `docs/creating-worlds.md` gets a section with a doctested example. The kernel is unchanged.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19).
   - **Balance tax, not income tax.** The leak is idle balances held by satiated agents (report §5), and a balance tax reads only the agent's own state. An income tax needs per-agent income, which no property records, so it waits for ticket 44's income accounts (SRS 6.1). Unemployment benefit needs a property that records unsold hours, so it is deferred too.
   - **Pass-through budget.** Without debt the state cannot run a deficit, and money held above its reserve is exactly the sink this ticket closes. A cap leaves money idle by the modeller's choice.
   - **Rounding.** `share::split` gives rounding that is unbiased per agent.
   - **Policy values** are scenario settings, not ticket questions.
3. **All-household direction criterion replaced** (economist, on the user's delegation, 2026-12-21). The pension lowered all-household hunger in only 17/24 seeds, short of 19. Ruled: the criterion was wrong, not the module. Households with no worker are ~1.2% of need in days 181–360 (year one is still the collapse, report §4.3), so the aggregate is workers' hunger: workers +0.1 points mean, lower in 15/24, spread −9 to +16. No-worker hunger −79.7 points, 24/24. A nonzero `exempt` was rejected as fitting (exempt 100: 18/24; 750: 14/24). Replaced by a non-worsening bound.
   - **Finding**, chosen after seeing year one so not a prediction: over days 541–720 of a 720-day run, all-household hunger is lower in 22/24 seeds (mean −10.8 points), workers' in 22/24 (−8.4), with no-worker households at 2.5–3.7% of need.

## Progress

- [x] 1. Balance tax above the exemption, exact case (module `fiscal` registered; full parameter list declared).
- [x] 2. Tax rounding by chance: mean 1.5 over 10,000 periods (passed at once; kept as protection).
- [x] 3. Equal transfers of the state's money via `share::split` (stream `transfer`), with the `at_most` cap.
- [x] 4. `eligible`/`eligible_at_most`, `reserve`, `at_most` cap; refusal of an unusable `eligible`.
- [x] 5. Nothing before `effective` (defaults to `announced`, default 1); `effective` < `announced` refused; exactly one active state.
- [x] 6. Conservation each tick, no negative holding, determinism, checkpoint mid-period (passed at once; kept as protection).
- [x] 7. Flagship fixture with tax 0 and `at_most` 0 runs identically to the model without the module (passed at once; kept).
- [x] 8. Pension direction test on the flagship, 24 seeds (passes: no-worker lower 24/24, all-household higher 7/24; criterion revised in Decision 3).
- [x] 9. `docs/creating-worlds.md` section with a doctested example; Description complete.
- [x] Review fixes: `paid` = state type refused; order and money refusals tested; Description and doctest tightened.
