# 100: Lengnick comparison tooling and one file per seed

**Status:** resolved
**Level:** Critical
**Blocked by:** 99
**Blocks:** 101
**SRS:** 17.1, 17.3
**Test seams:** `tools/docking/lengnick/stats.ts` with `stats.test.ts`; `tools/docking/lengnick/compare.ts` with its vitest; `tools/docking/lengnick/generate.ts` with `generate.test.ts`
**Test command:** `npm run check`

## Goal

Split from ticket 81 by the economist's triage, approved by the user (2026-12-29). Build and test the code that reduces engine and reference output to the pre-registered statistics (ticket 99), and make the full runs safe to run later: today `run_in_order` (`crates/experiment/src/run.rs`) keeps every run in memory and prints only at the end (main ≈ 70M firm-size values, p8 ≈ 170M), so a failure loses everything. Every test run here stays far under two hours (user, 2026-12-29).

## Acceptance criteria

- [x] `stats.ts`, each with hand-worked examples in `stats.test.ts`: g1, nearest-rank percentile, Spearman with average ranks, Mann–Whitney with ties, Hodges–Lehmann with CI, Vargha–Delaney A with CI, Welch t, OLS 99% CI, paired t, Clopper–Pearson, median-in-band.
- [x] `compare.ts` reads engine rows and reference month records as a stream and reduces each run to its statistics, computing P4's g1 while reading firm sizes (never holding a run's sizes). Tested on main/0's 120-month fingerprinted rows and a 120-month reference run.
- [x] `compare.ts --report` turns a directory of reduced runs into `docs/docking/lengnick-2013/results.json`, tested on a small fixture.
- [x] `generate.ts` writes one experiment file per seed for main, ic2, p8 and sens, as `p6/` already does; `firm_size` is dropped from p8, sens and p7, which do not need it. The label test still passes.
- [x] The circulation run of ticket 99 has its experiment file.
- [x] The economist passes the statistics against ticket 99.

## Progress

- G1: main, ic2, p8 and sens-S1..S10 are one experiment file per seed (`<label>/<i>.json`); fingerprint.ts reads `main/0.json`; the 120-month fingerprint still matches.
- G2: `firm_size` is recorded only by main and ic2 (and the pilots); p8, sens, p7h, p7c and p6 drop it.
- G3: `experiments/circ.json`, the circulation run (one seed, 1,120 months, every day, household and firm money).
- S1: `stats.ts` g1, nearest-rank percentile, median-in-band (n = 100), exact streaming g1 (BigInt power sums).
- S2: average ranks and Spearman ρ (Pearson on average ranks).
- S3: two-sided Mann–Whitney, tie-corrected normal approximation, accurate erfc.
- S4: Hodges–Lehmann shift with the Moses 99% interval and the shift relative to the reference median.
- S5: Vargha–Delaney A with the unpooled Brunner–Munzel 99% interval, clipped to [0, 1].
- S6: Student t CDF and quantile for real df, one-sided Welch and paired t, OLS slope with its t interval.
- S7: exact Clopper–Pearson interval (Beta quantiles by bisection).
- S8: cycle length T / j* from the periodogram, j = 5..500, ties to the smaller j.
- S9: HP filter cycle (banded LDLᵀ) and the Pearson cross-correlogram r(k), k = −8..8.
- C1: `compare.ts` `readRows` streams the runner output's rows from any chunking; fixture main/0 120 months hashes to its fingerprint.
- C2: `engineMonths` + `reduceMonths` reduce an engine run to P1–P5, the reported statistics, ΔP and the first-1,000-month window; firm demand streams into the exact g1.
- C3: `referenceMonths` feeds reference records to the same reducer; burn-in rule checked (reference burnIn k − 1, reduced with 1).
- C4a: `reduceP6` (ΔP, ΔY over the last 60 months, Δm from `issued`); shared `groupTicks`.
- C4b: `reduceP7h` (recession and boom cut ticks by nearest-rank p10/p90 after month 60).
- C4c: `reduceP7c` (D_j over continuation months 1–36 and their mean).
- C4d: `reduceP8` (mean U and mean unsatisfied demand per configuration).
- C4e: `reduceCirc` (household money share by day of month, the last 3 months, day 20 below day 1, conservation on every day).
- C5a: `report(dir)` docking section (Mann–Whitney, A, Hodges–Lehmann per statistic; consistent; docks).
- C5b: report sections `paper` (P1 median-in-band, P2–P5 sign counts with Clopper–Pearson) and `ic2`.
- C5c: report sections `p6` (OLS 99% CIs), `p7` (paired t over histories), `p8` (a: Welch violations and decline; b, c: self-organisation).
- C5d: report sections `sensitivity` (numbers beside main/0..19's first 1,000 months, no verdict), `reported` (pooled ΔP percentiles, Fig 7 bands, cut rates) and `circulation`.
- C6: CLI `reduce <kind> <file>`, `reference <seed>`, `--report <dir> [--out]` (default `docs/docking/lengnick-2013/results.json`).
- R1 (review): runs without firm sizes (sens, p8) reduce with p4G1 = null.
- R2 (review): p7h is one experiment file per seed (`p7h/<i>.json`).
- R3 (review): each reduction refuses a second seed or scenario; `readRows` refuses a truncated document.
- R4 (review): S3 reduced with its own definitions (weighted ΔP, ΔP over 3 and 12 months, V_end); sensitivity points report cut rates.
- R5 (review): NaN fails loudly; HL relative null at a zero median; band (c) only an upper bound; run lengths checked per family.
- R7 (amendment 2026-12-29 third): sensitivity outcomes and same/differs verdict for 20 runs.
- R8 (review round 2): empty runner output and a null p4G1 in main or reference are refused.
## Comments

- 2026-12-29 (Master): reviewer and economist passed after two rounds; the economist passes the statistics against ticket 99. Amendment "2026-12-29, third" (user-approved) fixes the 20-run sensitivity verdict and S3's definitions. Fresh qa VERIFY passed end to end (reduce main, reference, --report).
