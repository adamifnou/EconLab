# Scale baseline before ticket 44

Ticket 107. This is the baseline from before ticket 44 adds per-tick balance-sheet and flow-matrix checks. To measure what 44 costs, ticket 44 reruns the same two commands on the same model (`growth_village`, SRS 22: issued money, adjusting prices, population, business lifecycle) and compares with this file.

These are measured results, not supported capacities (SRS 19.1).

## Machine and conditions

| | |
|---|---|
| Commit | f1f6751 |
| Date | 2026-12-31 |
| Chip | Apple M2, 16 GiB |
| OS | macOS 15.7.5 (arm64) |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Build | `CARGO_BUILD_JOBS=4 cargo build --release -p econlab-bench` |
| Alone on the machine | yes: `pgrep -fl "cargo\|rustc\|econlab-experiment\|nextest\|econlab-bench"` was empty before each run; the two runs were one after the other, with no other build, test or experiment running |

## Commands

1. `/usr/bin/time -l target/release/econlab-bench`: every tier plus 10,000 people for 50 years (`Plan::full()`). It writes `docs/benchmarks/phase-2.md`; that file was restored afterwards, because `docs/phase-2-exit.md` cites it.
2. `/usr/bin/time -l target/release/econlab-bench --scale`: 300,000 people for 360 days (`Plan::scale()`), written to `target/benchmarks/scale.md`.

## Results

| | 10,000 people, 50 years | 300,000 people, 1 year |
|---|---|---|
| Wall time (`time -l`, whole run) | 391.0 s | 336.7 s |
| Tick time | 375.4 s total over 18,000 ticks | 294.0 s (median x 360; the report gives no total) |
| Median tick | 23,263 us (Medium tier, 10,000 people, year 1) | 816,724 us |
| p95 tick | 25,058 us (Medium tier); in the 50-year run the worst yearly p95 is 29,052 us (year 4) | 884,082 us |
| Max tick | 30,423 us (Medium tier) | 915,595 us |
| Peak heap (counting allocator) | 24,966,359 bytes (Medium tier, 1 year) | 793,855,437 bytes |
| Peak RSS (`maximum resident set size`) | 228,048,896 bytes (whole run, every tier: likely set by the 50,000-person Advanced tier, not the 10,000-person 50-year run) | 1,006,780,416 bytes |
| Peak memory footprint (`time -l`) | 85,509,504 bytes | 649,104,128 bytes |
| Checkpoint save, load, size | 9,262 us, 19,857 us, 2,894,871 bytes | 305,314 us, 643,329 us, 87,113,576 bytes |
| AC-20 (50 years under one hour) | PASS, 376 s | not run (one year only) |

Per tick, 30 times the people costs 35 times the median time (816,724 / 23,263): slightly worse than linear.

## 300,000 people over 50 years: an extrapolation

This is an estimate, not a measurement. A 50-year run at 300,000 would take hours (the project allows experiments under 2 hours only until the build is done).

**Time.** Year-1 tick time x 50 x the 10,000-person ratio of the 50-year total to 50 x year 1.

- Year 1 at 300,000: 294.0 s (median x 360).
- Ratio at 10,000, on the same median x 360 basis: 375.4 s / (23,263 us x 360 x 50 = 418.7 s) = 0.90.
- Estimate: 294.0 x 50 x 0.90 = 13,200 s, about **3.7 hours**, against the one-hour target.
- Range: using instead the Decades year-1 total (9.35 s) as the base gives ratio 0.80 and 3.3 h; the triage method's `phase-2.md` ratio (1.08, from 462 s / (8.56 s x 50)) gives 4.4 h, but mixes bases; on the median x 360 basis `phase-2.md` gives 462.4 s / (21,087 us x 360 x 50) = 1.22 and 5.0 h. Every choice misses the one-hour target by a factor of 3 to 5.

**Memory.** Year-1 peak heap x the 10,000-person heap growth over 50 years.

- Today the Decades year-end heap went from 2,970,086 bytes (year 1) to 2,944,830 bytes (year 50): x0.99, so about **0.79 GB** peak heap.
- With the `phase-2.md` growth (x1.47) instead: about 1.17 GB peak heap, and peak RSS about 1.5 GB by the same factor. Either fits in 16 GiB.

## Compared with `phase-2.md`

`phase-2.md` was measured at commit 1ffa336 on 2026-12-12, on the same machine. Over 1,400 commits since then, the model's dynamics changed too (ended entities by year 50: 32,749 then, 12,923 now), so the differences are not only speed.

| | `phase-2.md` (1ffa336) | Now (f1f6751) | Change |
|---|---|---|---|
| 50 years at 10,000, total tick time | 462.4 s | 375.4 s | -19% |
| AC-20 time | 463 s, PASS | 376 s, PASS | |
| Decades year 1 tick time | 8.56 s | 9.35 s | +9% |
| Decades year 50 tick time | 6.80 s | 5.13 s | -25% |
| Decades heap, year 1 then year 50 | 5,583,751 then 8,230,263 bytes (x1.47) | 2,970,086 then 2,944,830 bytes (x0.99) | no growth now |
| Bytes per entity, year 1 | 275 | 146 | -47% |
| Medium (10,000, 1 year) median, p95 | 21,087, 23,247 us | 23,263, 25,058 us | +10%, +8% |
| Medium peak heap | 27,558,832 bytes | 24,966,359 bytes | -9% |
| Advanced (50,000, 30 days) median, p95 | 114,800, 139,226 us | 128,001, 135,004 us | +12%, -3% |
| Advanced peak heap | 125,911,379 bytes | 114,233,146 bytes | -9% |
| Peak RSS | not recorded | 228,048,896 bytes | |
| 300,000, 1 year | not run | 816,724 us median | |

The 50-year run is faster today mostly because late decades are cheaper; single ticks in year 1 are about 10% slower. The triage estimate in ticket 107 (0.7 s per tick at 300,000) was low: the median is 0.82 s.
