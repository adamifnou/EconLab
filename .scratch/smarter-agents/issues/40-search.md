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

## Progress

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Lengnick (p.107): the new seller is sampled in proportion to its staff; a demand-constrained household rewires (ψQuant = 0.25); employed households search on the job (π = 0.1, or 1 if below the reservation wage).

**Master, 2026-12-20 (economist triage of 54–65):** The labour side needs 56 (lasting employment) as a blocker. Strike "which adapts": the reservation-wage rule is ticket 58. Lengnick's variants are ticket 63 (sequential purchases), ticket 64 (price and quantity search) and ticket 65 (on-the-job search, first-acceptable acceptance).
