# 70: Existing village models spend from the plan, not from need

**Status:** ready-for-agent
**Level:** Critical (it changes demand, and so transactions)
**Blocked by:** 41, 68 (full-information mode: villages have no known sellers)
**SRS:** 7.2, 7.4, 9.2
**Test seams:** `subsistence` through `step_days` in `crates/mechanisms/tests/`; a reported run through `crates/experiment`
**Test command:** `cargo test`

## Goal

The flagship study found the root leak: demand is capped at need plus reserve (`subsistence.rs`), so income above need is never spent, money concentrates, and the economy sinks into a demand trap (`docs/research/2026-12-19-flagship-simulation.md` §5, §8.1). Ticket 41 adds a spending plan from money and prices. Only ticket 63 reads it, so the existing village models would not use it until 63 lands, about 17 tickets later.

Give `subsistence` an optional `plan` parameter, the name of 41's planned-spending property, and a `plan_scale`, the plan's sub-units per whole good. When `plan` is set:

- **Want.** Each tick's `wanted` is that tick's share of the period's plan. It is split over the period's ticks by cumulative rounding with one keyed phase draw per household per period (protocol §8.3, `share::split`), and converted to whole goods by `plan_scale`. Held stock is not subtracted. `need` does not cap it. `reserve` must be 0: loading with both is refused.
- **Urgent.** urgent = min(need − held, wanted), never below 0, so allocation rules that read it stay meaningful.
- **Eating.** The household eats everything it holds at eating time, so purchases do not pile up. `unmet` is still need minus eaten, never below 0, so hunger stays measurable.

- **When.** The plan is read once per period, after 41 updates it, and that period's split is fixed then.
- **Units.** 41's α is not neutral to the size of the good unit: the share spent is z^(α−1), with z in goods (protocol A11). The description and the guide say so.

Without `plan`, `subsistence` is unchanged.

## Acceptance criteria

- [ ] A plan of 42 goods over a 21-tick month gives `wanted` 2 on each tick. A plan of 43 gives 2 or 3 per tick, summing to 43, with the extra unit's tick set by the keyed draw, never always the first.
- [ ] A household with need 1 and a plan of 63 goods a month wants 3 on each tick, not 1.
- [ ] It eats everything it bought. `unmet` is 0 when it ate at least its need, and need minus eaten otherwise.
- [ ] Loading with `plan` set and `reserve` above 0 is refused, naming both.
- [ ] Without `plan`, every existing fixture is unchanged.
- [ ] Goods and money are conserved and runs are deterministic. The description states the new rule.
- [ ] Reported, not pass/fail: the flagship model with and without the plan over 20 seeds. Report the top-10% share of household money, hunger, and output at year 30. Patterns are observations here, never targets.

## Decisions

1. Drafted by the Master (2026-12-20), on the user's request, so the existing models can use ticket 41 before 63 lands.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), with 68's full-information mode, 41's scale parameters, the once-per-period read and the unit note added.
3. Master, at delivery (2026-12-26): the parameters follow ticket 63's `adjusting_prices` names: `plan`, `plan_scale` (default 1) and `plan_period` (required with `plan`). The day's share uses 63's formula and its stream `plan`, keyed by household and the period's first tick. With `plan`, `wanted` and `urgent` are set by a separate daily process in the `production` phase, after every `planning` process, so the plan `planned_spending` (same period, `at: start`) writes on the period's first tick is read whatever the module order, and stays fixed for the period. Labour stays in `planning`.
4. The user (2026-12-26): `random_need`, which shares the install with `subsistence` and drives the flagship model, gets the same `plan` option.
5. The user (2026-12-26), after review: the plan is kept once a period. A required-with-`plan` parameter `fixed_plan` names a mutable whole-number household property; on the period's first tick the plan is copied into it, and every day of the period splits the copy. With `planned_spending` at `end` this gives a one-tick lag instead of a mixed month. A household created mid-period splits the value its `fixed_plan` was created with (nothing if 0) until the next period.

## Progress

- [x] 1. With `plan`, each tick wants its share of the period's plan, whatever is held (shared `share::planned_today`, also used by 63's market).
- [x] 2. A 43-good plan splits into 2s and 3s on varying ticks, at any plan scale (protection; passed at once).
- [x] 3. With a plan, need does not cap the want; urgent = max(0, min(need − held, wanted)).
- [x] 4. With a plan, the household eats everything it holds; unmet = max(0, need − eaten).
- [x] 5. Refusals: a plan with any reserve but 0; plan without plan_period; plan_period not of the calendar; plan naming a missing property; plan_scale or plan_period without plan.
- [x] 6. random_need takes the same plan options (wants from the plan, eats all, refuses a reserve).
- [x] 7. A village fed by planned_spending wants the plan, conserves goods and money and repeats by seed (protection; passed at once).
- [x] 8. Descriptions and the guide state the plan rule, the stream, the refusals and the unit note.
- [x] 9. The plan is kept in `fixed_plan` on the period's first tick; a change waits for the next period (user decision after review).
- [x] 10. A `fixed_plan` naming the plan or a property the module sets is refused (review).
- [x] Report: flagship with and without the plan, 20 seeds, 30 years: docs/research/2026-12-26-plan-village/README.md.
