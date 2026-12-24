# 40: Limited information and search in the goods and labour markets

**Status:** resolved
**Level:** Critical
**Blocked by:** 32, 37, 56 (labour side)
**SRS:** 7.3, 9.1 to 9.3, 17.2, 23.9
**Test seams:** the market modules through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Buyers see a keyed random sample of k sellers (k per agent) and keep a set of known sellers, switching only when the price gap exceeds a threshold. Buyers are served in a keyed random order. The unemployed sample m vacancies and accept the best wage at or above their reservation wage (rule: ticket 58). May be split into goods and labour at delivery.

## Acceptance criteria

- [x] A "full information" setting reproduces today's market exactly.
- [x] Smaller k leaves more price dispersion, measured as the coefficient of variation of posted prices: paired one-sided test, p < 0.01, 50 seeds. (The spec's own example.)
- [x] A higher switching threshold gives longer customer relationships.
- [x] Every buyer's mean position in the service order is uniform within a binomial interval.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. Audit (economist and reviewer, 2026-12-24; approved by the user). **Order on a month's first tick** (blocking finding 1). Fire-cut (62) → `vacancy_wage` (61) → hire decision (39) → search (40, 65) → `employment` planning, each with a test. Example: a worker hired on the month's first tick ends the month paid in full (60, not ⌊60·20/21⌋ = 57) and not jobless, so `reservation_wage` does not cut ω. Record the order in `docs/docking/lengnick-2013.md`.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). **Storing known sellers** (blocking finding 2). The kernel has no list values (`schema.rs:36-55`). Settle how a household keeps k known sellers (k from 3 to 10 for P8c), e.g. numbered reference slots or link entities, so that it survives a checkpoint and the kernel stays neutral (SRS 3.2). 63 and 64 reuse the same design for their per-seller records.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). A hire lowers the firm's `vacancies` by 1 (39 opens them).
5. Audit (economist and reviewer, 2026-12-24; approved by the user). **Starting network** (IC-1). 40 also builds it: 7 distinct random sellers per household and 10 workers per firm, assigned by a keyed shuffle.
6. Audit (economist and reviewer, 2026-12-24; approved by the user). The keyed serving-order criterion is shared with 63; 63 reuses this test.
7. Delivery (user, 2026-12-24). **One ticket**, goods and labour together. **Test seams confirmed** as written above.
8. Delivery (user, 2026-12-24). **Known sellers are link entities** (settles Decision 3): one entity per household–seller link, of a type the manifest names, with mutable reference properties `buyer` and `seller`. A switch rewrites `seller`. 63 and 64 add per-seller fields to the same type.
9. Delivery (user, 2026-12-24). **Goods search is an option on `adjusting_prices`** (goods half of `market.rs`; the labour half is unchanged). Parameters: `link` (the link type; absent = today's market exactly), `known` (k, whole ≥ 1, per agent, needs `link`), `switch_ppm` (0 to 1,000,000, default 0, needs `link`). Each day, in the goods process, before trade:
   - A household with fewer than k links to active sellers gets new links to distinct sellers it does not know, drawn by a keyed shuffle, until it has k or knows every seller. This builds the starting network (Decision 5: k = 7) and replaces links to closed sellers.
   - Search: each household draws one active seller it does not know and one of its known sellers, both uniformly; it switches the link when p_new × 1,000,000 < p_old × (1,000,000 − switch_ppm). Lengnick's draw ∝ employees and ψ gate are variants (ticket 63/64).
   - Trade: households are served one at a time in a keyed random order, new each day; each buys from its known sellers, cheapest first (ties by identifier), up to its money and `wanted`. Repricing is unchanged: a seller that sold out raises its price, others lower it.
   - A greater threshold than 0 with equal prices never switches.
10. Delivery (Master, 2026-12-24). **Labour search is a new module `job_search`.** Parameters: `worker`, `firm`, `every`, `at` (only `start`), `sample` (m, whole ≥ 1, per agent), optional `staff` (whole ≥ 0). At each period's start, in phase `planning`, listed after `inventory_pricing` and before `employment` (Decision 2): active workers with no employer are served in a keyed random order; each draws m distinct active firms with vacancies > 0 (all of them if fewer), takes the highest wage at or above its `reservation_wage` (ties: first drawn), sets its employer to that firm and lowers the firm's vacancies by 1 (Decision 4). A worker with no acceptable offer stays unemployed. With `staff`, on the run's first tick in phase `demographics` (before `inventory_pricing_refresh` sets L*), workers with no employer are shuffled by key and `staff` assigned to each active firm in identifier order (Decision 5: 10).
11. Delivery (Master, 2026-12-24). **Vacancy expiry** (comment of 2026-12-24): search reads `vacancies` as ticket 62 leaves them. One open vacancy at most is 62's `one_vacancy` option (S5); the default carries vacancies over as 62 decided. Lengnick's first-acceptable acceptance and on-the-job search stay in 65.

## Progress

- G1: with `link` and `known`, each household gets links to k distinct active sellers before trade (stream `search`).
- G2: with `link`, households buy only from known sellers, cheapest first, ties by identifier.
- G3: buyers are served in a new keyed random order each day (stream `service`).
- G4: each day a household compares one unknown and one known seller and rewrites the link past `switch_ppm`.
- G5: new links are active; a link to a closed seller is rewritten to a new active seller; newcomers get k links. (Dead links beyond available sellers remain: review item.)
- G6: install refuses bad link types, missing or out-of-range `known`, `switch_ppm` above 1,000,000, and `known` or `switch_ppm` without `link`.
- G7: a search run resumes from a checkpoint unchanged (passed at once).
- G8–G9: experiment direction tests (smaller k → higher price CV, 50/50 seeds; higher `switch_ppm` → fewer switches, 50/50) passed at once.
- L1: new module `job_search`: an unemployed worker takes the highest acceptable wage among m sampled firms with vacancies; that firm loses a vacancy.
- L2: unemployed workers are served in a new keyed random order each period (stream `job_order`); edge cases (no acceptable wage, fewer firms than m, filled firm not drawn, employed do not search) passed at once.
- L3: `staff` assigns starting workers to each firm on the first tick, in `demographics` before targets are set (stream `job_staff`).
- L4–L5: Decision 2 month order (hired on first tick paid 60, not jobless, ω not cut), install refusals and checkpoint resume: all passed at once.
- Review: reviewer and economist found nothing blocking; descriptions completed, G8 uses equal starting prices (k=2 CV ≈ 0.025 vs k=8 0, 50/50), per-agent `known` and `sample` tested. Fresh QA verified (mutations of service order, switch threshold and job order each fail a test).

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Lengnick (p.107): the new seller is sampled in proportion to its staff; a demand-constrained household rewires (ψQuant = 0.25); employed households search on the job (π = 0.1, or 1 if below the reservation wage).

**Master, 2026-12-20 (economist triage of 54–65):** The labour side needs 56 (lasting employment) as a blocker. Strike "which adapts": the reservation-wage rule is ticket 58. Lengnick's variants are ticket 63 (sequential purchases), ticket 64 (price and quantity search) and ticket 65 (on-the-job search, first-acceptable acceptance).

**Master, 2026-12-24 (economist review of 39):** Under 39's default, `vacancies` only grows: each month below the band adds 1, and a fire does not cancel an open vacancy. Three unfilled months leave 3 open, so search could fill three jobs in one month, against fn 18's one hire a month, and `vacancy_wage` keeps raising the wage of a firm that is firing. The paper (p.106) speaks of "a position offered last month". Decide here, or in 62, whether a vacancy expires after a month or is capped at 1.

**Master, 2026-12-24 (review of 40):**
- Equal-price known sellers sell lowest identifier first, while the old path breaks ties by chance — revisit in 63.
- `staff` fills firms in identifier order, so with fewer workers than firms × staff the high-id firms get none (harmless at Lengnick's 1000/100/10).
- Links of closed households are never closed and are read every day, so with population turnover they accumulate — no ticket yet.
- The docking gaps in (A) (`docs/docking/lengnick-2013.md`, row "Seven type A links").
