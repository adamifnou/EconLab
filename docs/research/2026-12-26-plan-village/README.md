# Does the flagship village change when households spend from a plan? (ticket 70)

Observations only. Nothing here is a target, and the plan model was not tuned.

## What was run

- `model.json`: the 2026-12-19 flagship, unchanged (copied; `base`).
- `model-plan.json`: `make_model_plan.py` applied to it (`plan`). It adds household properties `mean_price`, `plan`, `fixed_plan` and `unpriced`, and these modules:
  - `mean_price`, full information (no `link`), every month, `at: start`.
  - `planned_spending` for households, every month, `at: start`, alpha 9/10 (the docking spec's value), `price_unit` 1, `plan_unit` 1, reading the mean price.
  - `random_need` with `plan`, `fixed_plan`, `plan_period: month` (30 ticks), `plan_scale: 65536` (65536 times `plan_unit`) and `reserve` 0. The `alarm` and `calm` rules still write `reserve_own`, which is no longer read.
- 20 seeds (1 to 20), 10,800 days (30 years). Measured with the flagship's probe (`../2026-12-19-flagship/probe`, release build), one row per seed per 360 days: `results/base.csv`, `results/plan.csv`; summary in `results/analysis.txt`.
- `experiment.json` and `experiment-plan.json` are the same runs for `econlab-experiment` (20 seeds, 10,800 days, sampled every 360). They were not completed because of machine load, and the probe gives the same state and more (flows and shares). Neither model refused to load or failed mid-run. Accounting residuals (money, bread, capital) were 0 in every window and seed for both models.

## Rerun

```sh
export PATH=$HOME/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin:$PATH
F=docs/research/2026-12-26-plan-village
python3 $F/make_model_plan.py            # regenerates model-plan.json
CARGO_TARGET_DIR=/tmp/probe-target cargo build --release --offline --manifest-path docs/research/2026-12-19-flagship/probe/Cargo.toml
P=/tmp/probe-target/release/flagship-probe
$P $F/model.json base 1 20 10800 360 > $F/results/base.csv        # about 13 min each, one at a time
$P $F/model-plan.json plan 1 20 10800 360 > $F/results/plan.csv
python3 $F/analyse.py
```

## Year 30 (days 10,441 to 10,800), mean (sd) over 20 seeds

| | base | plan |
|---|---|---|
| Top-10% share of household money | 0.984 (0.011) | 0.322 (0.12) |
| Household money Gini | 0.987 (0.006) | 0.465 (0.11) |
| Hunger: unmet need / need | 0.323 (0.008) | 0.774 (0.13) |
| Households with unmet need, share of household-days | 0.405 (0.013) | 0.867 (0.10) |
| Output: bread made per day | 3,100 (73) | 1,461 (860) |
| Unsold labour hours / supplied | 0.463 (0.004) | 0.743 (0.15) |
| Bakeries | 5.7 (2.3) | 14.9 (6.2) |
| Median wage, median price | 1, 1.6 | 2.35, 11.8 |

Hunger and output along the way (mean over seeds, year 1 / 5 / 10 / 20 / 30): base hunger 0.33 / 0.29 / 0.31 / 0.32 / 0.32, plan hunger 0.91 / 0.63 / 0.65 / 0.75 / 0.77; base output 3,123 / 3,333 / 3,223 / 3,113 / 3,100, plan output 598 / 2,360 / 2,368 / 1,596 / 1,461.

## Observations

- Money no longer piles up at the top: the top 10% hold about 32% instead of 98%, and the Gini falls from 0.99 to 0.47. This is the pattern the ticket targeted.
- In this setup, though, hunger is worse, not better: 77% of need goes unmet against 32%, and output is less than half the baseline. The spread across seeds is large (hunger 0.47 to 0.94, output 372 to 3,461 loaves a day).
- Prices and wages stay far above the baseline's floor of 1 (median price 11.8, with seeds up to 67), and unemployment is higher. Bakeries are more numerous (15 against 6) but sell less.
- Not tested, so only a reading: households now eat everything they hold, and their purchases follow a plan of z^0.9 goods, with z computed in single loaves at a mean price of tens to hundreds of money units. Which of alpha, the unit of the good, the monthly plan period and the one-tick-old mean price causes the weak demand was not isolated; that would need variations (for instance alpha 1, or plan every 7 days).
- This is one calibration, taken once. The flagship's other findings (wage floor, hoarding) were not re-examined for the plan model.
