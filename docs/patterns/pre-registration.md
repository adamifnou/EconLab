# Pattern report: pre-registration (ticket 42)

Fixed on 2026-12-29, before any run, by the economist on the user's delegation. The user decided the run sizes. Nothing here changes after a run has started. Each pattern is reported as **observed**, **not observed** or **not measurable**. Parameters are not tuned.

"CI" means a 95% t-interval across seeds (`Summary` in `crates/experiment/src/statistics.rs`). "Paired" means the difference is taken within each seed, and the CI is computed on those differences.

## Runs

- **L: Lengnick ic1.** `docs/docking/lengnick-2013/ic1.json`, unchanged. Seeds 1 to 100, 600 months (50 years), one row per month (21 ticks). The first 120 months are burn-in and are discarded, which leaves 480 months to analyse. About 77 minutes. Household and firm-size arrays are recorded once a year; prices and output are recorded monthly. Report: ticket 42.
- **V: plan village.** `docs/research/2026-12-26-plan-village/model-plan.json`, unchanged. Seeds 1 to 100, 50 years, one row per 360 days, plus all `found` and `close` events. The first 5 years are burn-in. This run takes about two hours or more. The user has scheduled it for after the EconLab build is finished. Report: ticket 104.
- L has a fixed set of firms, so it cannot show an exit hazard. V shows only the exit hazard, because its bakeries have no employee count. The other patterns are not judged in V.
- Only one run goes at a time.

## Measures and criteria

### 1. Prices (L)

- **Dispersion:** the coefficient of variation (CV) of posted prices across active sellers at one tick, meaning the population sd divided by the mean. It is averaged over the analysed months within each seed. **Observed if the CI lower bound is above 0.01.** Example: prices [90, 100, 110] give a CV of 0.0816.
- **Steps:** the share of seller-month transitions in which the price changed. **Observed if the CI lies within (0, 0.5).** Example: the price path [100, 100, 102, 102, 102, 99] has 2 changes in 5 transitions, a share of 0.4. The mean spell length, 1 / share, is reported without a criterion.

### 2. Booms and busts (L)

- **Series:** monthly output (the flow of the good made) and employment (the total of firm employees), each with its mean removed.
- **Periodogram:** I_j = |Σ_t x_t e^(−2πijt/N)|² for j = 1 … N/2.
- **Bands:** the cycle band B holds periods N/j from 18 to 96 months. The low band holds periods above 96 months and the high band periods below 18.
- **Criterion:** compute log(mean I in B / mean I in the low band) and log(mean I in B / mean I in the high band), for output and for employment separately. **Observed if all four have a CI lower bound above 0**, which shows a spectral peak at cycle periods.
- **Reported without a criterion:** the sd and lag-1 autocorrelation of the Baxter–King filtered series, for 18 to 96 months with K = 36. The weights are B_0 = (b − a)/π and B_j = (sin jb − sin ja)/(πj), with a = 2π/96 and b = 2π/18, shifted so that they sum to 0. A band-pass filter turns white noise into apparent cycles (the Slutsky–Yule effect), so the filtered autocorrelation cannot show that a cycle is real.

### 3. Inequality (L)

- **Wealth Gini G_w:** the Gini of household money at each year end.
- **Income Gini G_y:** the Gini of each household's gross money received over the same year, wages plus dividends.
- **Gap D = G_w − G_y:** averaged over years 11 to 50 within each seed. **Observed if the CI lower bound of D is above 0.**
- **"Much more unequal":** G_w / G_y is reported with its CI. It has no threshold.

### 4. Firm sizes (L)

- **S:** the share of firms whose employee count is below the cross-firm mean, at each year end, averaged over years 11 to 50. **Observed if the CI lower bound of S is above 0.5.** Example: sizes [1, 1, 2, 8] have a mean of 3, so S = 0.75.
- **Reported without a criterion:** the size Gini and the top 10%'s share of employment.

### 5. Exit hazard by age (V, ticket 104)

- **Cohort:** bakeries founded after the burn-in. The initial bakeries are excluded.
- **Age:** counted from the `found` tick. A bakery is young below 720 days of age and old from 720 days on.
- **Hazard:** h = exits / firm-years at risk in that age band. A firm still open at the end is censored: it adds exposure but no exit.
- **Criterion:** the paired difference h_young − h_old. **Observed if the CI lower bound is above 0.**
- **Dropped seeds:** a seed with no old exposure is dropped, and the number dropped is reported. If more than 20% of seeds are dropped, the pattern is "not measurable".
- **Example:** firm A exits at 1.5 years and firm B is censored at 5 years. h_young = 1 / 3.5 = 0.286 and h_old = 0 / 3 = 0.

## Benchmarks, not criteria

The thresholds 0.01 for the CV and 0.5 for S are weak "non-trivial" bars, not empirical targets. For reference only, L's values are reported next to these figures:

- Same-good price dispersion in scanner data is of the order of 0.1 to 0.2 (Kaplan & Menzio 2015).
- The monthly frequency of price changes is about 0.1 to 0.2 (Nakamura & Steinsson 2008).

## Caveats stated in advance

- Price stickiness in L comes partly from an assumption: `adopt_ppm` 0.75 acts like a Calvo draw. Only the inaction inside the inventory band is emergent.
- In L, firm sizes and household wealth start equal, so any skew that appears is emergent.
- V reflects its own world, in which about 77% of need goes unmet.
