# 39: Firms set prices, wages and hiring from expected demand, with an inaction band

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 32, 37, 38
**SRS:** 7.2, 7.3, 8.4, 8.5, 9.2, 9.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Beside `adjusting_prices`, opt-in. A firm compares its inventory with its expected sales. Below the lower band it raises its price by a per-agent step drawn uniformly and hires; above the upper band it cuts its price and fires; inside the band it does nothing. The price stays within a markup band over unit cost, and steps may be asymmetric (hire slowly, fire fast). Infrequent repricing then emerges from the band rather than from a coin flip.

## Acceptance criteria

- [ ] A wider band lowers the share of firm-days with a price change: one-sided paired Wilcoxon, p < 0.01, 50 seeds.
- [ ] A permanent rise in demand raises prices and employment against a paired baseline.
- [ ] The firm reads only its own state and its own expectations.
- [ ] Goods and money are conserved; runs are deterministic.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
