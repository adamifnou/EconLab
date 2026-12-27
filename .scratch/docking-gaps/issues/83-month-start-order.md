# 83: Order within a month: plan after this month's prices and search

**Status:** resolved
**Level:** Critical
**Blocked by:** 82
**SRS:** 7.3, 9.2
**Test seams:** manifest install, `step_days(1)`, and the order of processes as the simulation reports it, in `crates/mechanisms/tests/mean_price.rs` (or a new order test file)
**Test command:** `cargo test`

## Goal

Found by the economist at ticket 82's triage (2026-12-27). Lengnick's household plans its consumption after firms set this month's prices and after the month's seller search (protocol §2.2, A10, Fig 3 p.108). In EconLab, `mean_price` runs in phase `information` (`mean_price.rs:65`), before `inventory_pricing` and the search, so households plan on last month's prices and sellers.

The kernel runs phases in the manifest's order and processes within a phase in manifest order (`crates/kernel/src/simulation.rs:160`, stable sort). Reordering phases alone cannot fix it: `adaptive_expectations` and `inventory_pricing`'s refresh must stay before the price decision. No kernel change is needed.

Give `mean_price` an optional `phase` parameter (`information` or `planning`, default `information`). Together with ticket 82's search process in `planning`, a manifest can then list, on a month's first tick:

1. `adaptive_expectations` (d_old), 2. `inventory_pricing` refresh (last month's fire) — both in `information`; then in `planning`: 3. `vacancy_wage`, 4. `snapshot` of `price`, 5. `inventory_pricing` (hire, price), 6. `snapshot` of `vacancies` and `employer`, 7. `planned_shopping` search (price, then quantity), 8. `job_search`, then `employment` work, 9. `mean_price`, 10. `planned_spending`; then 11. the goods market (allocation) and production.

## Acceptance criteria

- [ ] With the default `phase`, existing `mean_price` tests and manifests are unchanged.
- [ ] A manifest listing the modules as above runs its processes in that order on a month's first tick.
- [ ] Worked example (economist): one household with money 9,800, linked only to seller A (`known` 1); A's and B's prices are 100. On tick 1, `inventory_pricing` raises A to 102 and cuts B to 98. With `price_search_ppm` 1,000,000 and `switch_percent` 1, the switch test 100 × 98 ≤ 99 × 102 (9,800 ≤ 10,098) holds, so the household moves to B; then `mean` = 98, z = 100 goods and the plan = 100^0.9 = 63.096 goods. The current order gives `mean` = 100, z = 98, plan 61.96 goods. Pin the pricing draws (for example `adopt_ppm` 1,000,000 and a step that does not depend on the draw), or set the prices by a fixture module, and say which.
- [ ] Because pricing draws are random, also: after `step_days(1)`, each household's `mean` equals the mean of its linked sellers' prices as they stand after the planning phase.

## Decisions

1. Drafted by the Master from the economist's triage of ticket 82 (2026-12-27).
2. Triage by the economist on the user's delegation (2026-12-27): fix, not amend. The search's separate `planning` process belongs to 82 (not yet built); 83 adds `mean_price`'s `phase` and the order test.

## Progress

- [x] `mean_price` takes an optional `phase`, `information` (default) or `planning`; any other value refuses install.
- [x] Month-start order test (Goal list; production before allocation, as the kernel's phases run) and the worked example, prices pinned by a fixture module `pricer` (passed at once after the phase; fail with `information`).
- [x] Random-draw property: each household's `mean` is the mean of its linked sellers' prices after the real `inventory_pricing` draws, seeds 1–6 (passed at once; fails with `information`).

## Comments

- Economist review (2026-12-27), outside this ticket: the kernel runs `production` before `allocation`, while Lengnick's day is goods market, then production. End-of-day stock is the same, but buyers here can buy today's output today, so rationing and the shortfall-driven seller switch happen less often than in Lengnick. The order test pins the kernel's order. Candidate docking gap.
