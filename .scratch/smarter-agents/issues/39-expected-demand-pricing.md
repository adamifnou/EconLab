# 39: Firms set prices, wages and hiring from expected demand, with an inaction band

**Status:** resolved
**Level:** Critical
**Blocked by:** 32, 37, 38, 54, 56
**SRS:** 7.2, 7.3, 8.4, 8.5, 9.2, 9.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; direction tests through `crates/experiment` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Beside `adjusting_prices`, opt-in. A firm compares its inventory with its expected sales. Below the lower band it raises its price by a per-agent step drawn uniformly and hires; above the upper band it cuts its price and fires; inside the band it does nothing. The price stays within a markup band over unit cost, and steps may be asymmetric (hire slowly, fire fast). Infrequent repricing then emerges from the band rather than from a coin flip.

## Acceptance criteria

- [x] A wider band lowers the share of firm-days with a price change: one-sided paired Wilcoxon, p < 0.01, 50 seeds.
- [x] A permanent rise in demand raises prices and employment against a paired baseline.
- [x] The firm reads only its own state and its own expectations.
- [x] Goods and money are conserved; runs are deterministic.
- [x] Bands (example w = 6,300,000, so mc = w/63,000 = 100 per milli-good; d_old = 100): i = 24 is below (4·24 = 96 < 100), so the firm hires and may raise. i = 25 and i = 100 are inside, so nothing changes. i = 101 is above, so the firm fires and may cut.
- [x] Upper bound: below the band, p = 114 raises (20·63000·114 < 23·w) and p = 115 does not, though the firm still hires.
- Cutting (A4): above the upper band a firm cuts by a fresh step from U[0, cut_ppm] only while 40·63000·p > 41·w; p = 103 and 110 cut, 102 does not. A price never falls below 1.
- Protection (passed at once): a fresh step per change, determinism, checkpoint-then-resume, and the order after `vacancy_wage`.
- Direction (passed at once, `crates/experiment/tests/inventory_pricing.rs`, test-only market stand-in): a wider band lowers the share of firm-days with a price change, and a lasting 1.5× rise in demand raises mean price and employment; one-sided Wilcoxon signed-rank, 50 paired seeds, p < 0.01.
- Review round 1: band edge, random fire pick and install refusals tested; demand-rise price measured over the post-shock months from a mid-band start at ϑ = 2%; `cut_ppm` of 1,000,000 refused (so a price never reaches 0 by arithmetic); overflow stops the run with an error; Description made current.
- Verify: conservation of goods and money and own-state reading tested. `npm run check` passes.
- [x] Lower bound (A4): above the band, p = 103 cuts (40·63000·103 > 41·w) and p = 102 does not. p = 110 cuts; the Fig 3 typo would forbid that cut.
- [x] Each price change draws a fresh step ν from U[0, ϑ], keyed by firm and tick. Two raises by one firm in successive months use different draws.
- [x] A price is considered only when inventory is outside the bands. θ is ticket 62.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. Audit (economist and reviewer, 2026-12-24; approved by the user). Add the paper's rules to the criteria: marginal cost mc = w/(21·λ); raise only if 20·63000·p < 23·w; cut only if 40·63000·p > 41·w; the bands 4·i < d_old and i > d_old; a fresh price step drawn each time; the A4 fix (cut while the price is above the *lower* bound).
3. Audit (economist and reviewer, 2026-12-24; approved by the user). The 2026-12-20 comment "hiring writes `employer`" is superseded by 56: hiring rules write `vacancies`, search writes `employer`. A hire decision adds 1 to the firm's `vacancies`; 40 lowers it on a hire; 62's L* rule is the option.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). The A2 option reads a named property, not "ticket 63's record" (39 is not blocked by 63).
5. Audit (economist and reviewer, 2026-12-24; approved by the user). On a month's first tick the order is fixed by ticket 40's decision: fire-cut → `vacancy_wage` → hire decision → search → `employment` planning.
6. Criteria for the paper's rules added by the economist (2026-12-24), from decision 2.

7. **Seams and readings confirmed by the user at delivery (2026-12-24).** Band, bound and step rules through `step_days` in `crates/mechanisms/tests/`. Direction tests in `crates/experiment/tests/` with a test-only stand-in that sells and produces, as ticket 61 did, since no goods market works with `employment` yet (ticket 40). New module `inventory_pricing`, phase `planning`, at each period's start, listed after `vacancy_wage`; demand is a named firm property (A2 and S1 differ only in the name). Bands, price bounds and steps in ppm; separate raise and cut step limits. One hire or fire per period. A hire adds 1 to `vacancies`; a fire unlinks one worker by keyed draw at once (62 adds the lag). The bounds gate the decision only, as in the paper: the new price is not clamped. Price never below 1.

## Progress

- Bands and hiring: below the lower band a firm adds 1 to `vacancies` on each period's first tick, the first included; inside the band nothing changes.
- Firing: above the upper band a firm unlinks one of its workers, picked by a draw keyed by firm and tick, on each period's first tick.
- Raising: below the lower band a firm raises its price by a fresh step from U[0, raise_ppm] only while 20·63000·p < 23·w (in ppm form); at p = 115 it keeps its price but still hires.

## Comments

**Master, 2026-12-19:** The flagship simulation (`docs/research/2026-12-19-flagship-simulation.md`, §5, §7 and §8.2) shows the cost of cost-blind pricing. Under `adjusting_prices`, wages and prices slide to the one-unit floor within a year. Under a minimum wage of 10, bakeries price at 0.74 of unit labour cost and bleed cash. This ticket's markup band over unit cost addresses both. Its direction tests could reuse the flagship model.

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** Lengnick (p.107) applies price steps with probability θ = 0.75 only inside the band conditions, draws the step fresh each time (ν ~ U[0, 0.02]), and bounds price by 1.025–1.15 × marginal cost. His wages follow unfilled vacancies, not demand.

**Master, 2026-12-20 (economist triage of 54–65):** Add 54 (start-of-period processes) and 56 (lasting employment, since hiring writes `employer`) as blockers. Also add an option to read demand as units requested rather than sales (protocol A2, S1), using ticket 63's record. Lengnick's extras (employment target, firing lag, θ) are ticket 62. Vacancy-driven wages are ticket 61, so wages leave this ticket's scope.

**Economist, review of 63 (2026-12-24):** sequential shopping (63) is reachable only through `adjusting_prices`, which also runs a daily labour market, owns `price` and `wage`, and reprices sellers after each market. Settle how Lengnick's monthly price and wage rules compose with it (property ownership); price percent 0 freezes the daily repricing.
