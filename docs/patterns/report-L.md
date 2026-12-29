# Pattern report: run L (Lengnick ic1), ticket 42

Run on 2026-12-29 under the pre-registration in `pre-registration.md`, which is unchanged. Nothing was tuned, and the run was not repeated. Patterns 1–4 are judged here. Pattern 5, the exit hazard, needs run V and belongs to ticket 104.

## Run

- **Experiment file:** `L.json`, which uses `docs/docking/lengnick-2013/ic1.json` unchanged (manifest hash `7ba38c6dc5165377`).
- **Seeds:** 1 to 100.
- **Length:** 600 months of 21 days each (12,600 days).
- **Rows:** prices, output and employment monthly; household money, household gross money received and firm sizes once a year (every 252 days).
- **Engine:** 0.1.0, native aarch64-macos, at commit `8c7b24c`.
- **Analysis:** `econlab-experiment patterns L.roles.json <output>`. The roles file sets the burn-in at tick 2520, so the analysis uses months 121–600 (N = 480) and years 11–50. It also sets the cycle band at 18–96 months, the Baxter–King lags at K = 36, and the top share at 10%.
- **Report:** the full output is in `L-report.json`. The 250 MB raw output is not committed. Rerunning the two commands above rebuilds it exactly.

"CI" means a 95% t-interval across the 100 seeds. Each seed contributes one value per measure.

## Verdicts

| Pattern | Criterion (pre-registered) | Result | Verdict |
|---|---|---|---|
| 1a Price dispersion | CI lower bound of the mean CV > 0.01 | CV 0.148 [0.143, 0.152] | **observed** |
| 1b Price steps | CI of the change share within (0, 0.5) | 0.293 [0.290, 0.295] | **observed** |
| 2 Booms and busts | all four log band ratios have CI lower bound > 0 | cycle vs low −3.58 [−3.66, −3.50] (output and employment); cycle vs high 4.36 [4.27, 4.45] | **not observed** |
| 3 Inequality | CI lower bound of D = G_w − G_y > 0 | D 0.027 [0.026, 0.027] | **observed** |
| 4 Firm sizes | CI lower bound of S > 0.5 | S 0.666 [0.663, 0.668] | **observed** |

## Reported without a criterion

| Measure | Mean [CI] |
|---|---|
| Mean price-spell length, 1 / (mean change share across seeds) | 3.42 months |
| Wealth Gini G_w | 0.160 [0.159, 0.161] |
| Income Gini G_y | 0.133 [0.132, 0.134] |
| G_w / G_y | 1.200 [1.198, 1.203] |
| Firm-size Gini | 0.651 [0.648, 0.655] |
| Top 10% firms' share of employment | 0.426 [0.422, 0.430] |
| Baxter–King sd, employment (workers) | 23.6 [22.7, 24.4] |
| Baxter–King sd, output (milli-goods a month) | 1.48 × 10⁶ [1.43, 1.54] × 10⁶ |
| Baxter–King lag-1 autocorrelation, output and employment | 0.984 [0.983, 0.985] |

The spell length is 1 over the mean share across seeds, not the mean of each seed's 1 / share. The pre-registration allows either. The filtered autocorrelation proves nothing about a cycle (Slutsky–Yule), as stated in advance.

## Benchmarks (reference only, not criteria)

- Price dispersion of 0.148 lies inside the 0.1–0.2 range of same-good scanner data (Kaplan & Menzio 2015). L has one good, so this compares orders of magnitude only.
- Prices change in 29% of seller-months. That is above the 10–20% monthly frequency of Nakamura & Steinsson (2008), so prices are less sticky than in the data.

## Reading the results

- **Prices:** both price patterns appear. Part of the stickiness is assumed rather than emergent, because `adopt_ppm` 0.75 acts like a Calvo draw (caveat stated in advance).
- **Booms and busts are not observed.** Fluctuation power at business-cycle periods (18–96 months) far exceeds power at periods under 18 months. It is far below power at periods over 96 months, by a factor of about e^3.6 ≈ 36. The economy drifts slowly rather than cycling: there is no spectral peak at cycle periods. Only the mean is removed before the periodogram, as pre-registered, so slow drift shows up as low-band power. A cycle peak riding on such drift would be hidden. That is a limit of the method, not tuning.
- **Output and employment are one series here.** In ic1, output is employment times a fixed productivity (`recipe` 1 worker-day to 3,000 milli-goods). Their band ratios and filtered autocorrelation are therefore identical, so the "four" cycle tests are really two independent ones.
- **Inequality:** wealth is more unequal than income in every analysed respect (D > 0), and both start equal, so the gap is emergent. The levels are low, though: G_w = 0.16 against roughly 0.7–0.8 in real economies. A ratio of 1.2 is not "much more unequal". The only income is wages and dividends, and money is fixed. Dividends are shared in proportion to money held (`payout` has no `weight`, so it weights by money), which feeds wealth back into income; even so, the gap stays small.
- **Firm sizes:** right-skewed. Two-thirds of firms are below the mean size, and the top 10% employ 43% of workers, from an equal start. This is emergent.

## Caveats

- Income is each household's gross money received in the year, which is the sum of positive changes to `money`. In ic1 only `employment` (wages) and `payout` (dividends) raise household money, and `planned_shopping` only pays out. The economist checks this in review.
- One model and one parameter set, as pre-registered. No sensitivity analysis is done here.
