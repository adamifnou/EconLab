# 40: Limited information and search in the goods and labour markets

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 32, 37, 56 (labour side)
**SRS:** 7.3, 9.1 to 9.3, 17.2, 23.9
**Test seams:** the market modules through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Buyers see a keyed random sample of k sellers (k per agent) and keep a set of known sellers, switching only when the price gap exceeds a threshold. Buyers are served in a keyed random order. The unemployed sample m vacancies and accept the best wage at or above their reservation wage (rule: ticket 58). May be split into goods and labour at delivery.

## Acceptance criteria

- [ ] A "full information" setting reproduces today's market exactly.
- [ ] Smaller k leaves more price dispersion, measured as the coefficient of variation of posted prices: paired one-sided test, p < 0.01, 50 seeds. (The spec's own example.)
- [ ] A higher switching threshold gives longer customer relationships.
- [ ] Every buyer's mean position in the service order is uniform within a binomial interval.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. Audit (economist and reviewer, 2026-12-24; approved by the user). **Order on a month's first tick** (blocking finding 1). Fire-cut (62) → `vacancy_wage` (61) → hire decision (39) → search (40, 65) → `employment` planning, each with a test. Example: a worker hired on the month's first tick ends the month paid in full (60, not ⌊60·20/21⌋ = 57) and not jobless, so `reservation_wage` does not cut ω. Record the order in `docs/docking/lengnick-2013.md`.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). **Storing known sellers** (blocking finding 2). The kernel has no list values (`schema.rs:36-55`). Settle how a household keeps k known sellers (k from 3 to 10 for P8c), e.g. numbered reference slots or link entities, so that it survives a checkpoint and the kernel stays neutral (SRS 3.2). 63 and 64 reuse the same design for their per-seller records.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). A hire lowers the firm's `vacancies` by 1 (39 opens them).
5. Audit (economist and reviewer, 2026-12-24; approved by the user). **Starting network** (IC-1). 40 also builds it: 7 distinct random sellers per household and 10 workers per firm, assigned by a keyed shuffle.
6. Audit (economist and reviewer, 2026-12-24; approved by the user). The keyed serving-order criterion is shared with 63; 63 reuses this test.

## Progress

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Lengnick (p.107): the new seller is sampled in proportion to its staff; a demand-constrained household rewires (ψQuant = 0.25); employed households search on the job (π = 0.1, or 1 if below the reservation wage).

**Master, 2026-12-20 (economist triage of 54–65):** The labour side needs 56 (lasting employment) as a blocker. Strike "which adapts": the reservation-wage rule is ticket 58. Lengnick's variants are ticket 63 (sequential purchases), ticket 64 (price and quantity search) and ticket 65 (on-the-job search, first-acceptable acceptance).

**Master, 2026-12-24 (economist review of 39):** Under 39's default, `vacancies` only grows: each month below the band adds 1, and a fire does not cancel an open vacancy. Three unfilled months leave 3 open, so search could fill three jobs in one month, against fn 18's one hire a month, and `vacancy_wage` keeps raising the wage of a firm that is firing. The paper (p.106) speaks of "a position offered last month". Decide here, or in 62, whether a vacancy expires after a month or is capped at 1.
