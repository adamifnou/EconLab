# Budget of ticket 44's accounting check

Ticket 44 allows the `accounting` module's tick-end check at most 5% on the median tick of `growth_village`, at 10,000 and 300,000 people, compared on one commit with and without the module. These are measured results, not supported capacities (SRS 19.1).

## Machine and conditions

| | |
|---|---|
| Commit | 826f369 |
| Date | 2027-01-01 |
| Chip | Apple M2, 16 GiB |
| Build | `CARGO_BUILD_JOBS=4 cargo build --release -p econlab-bench` |
| Alone on the machine | yes; the four runs one after another, nothing else running |

## Commands

1. `target/release/econlab-bench` and `target/release/econlab-bench --accounting`: every tier plus 10,000 people for 50 years.
2. `target/release/econlab-bench --scale` and `target/release/econlab-bench --scale --accounting`: 300,000 people for 360 days.

## Results

| Median tick | Without | With | Change | Budget (before-44.md × 1.05) |
|---|---|---|---|---|
| 10,000 people (Medium tier, year 1) | 24,796 us | 23,874 us | −3.7% (noise) | 24,426 us |
| 10,000 people, year 50 | 14,167 us | 14,597 us | +3.0% | |
| 300,000 people | 811,379 us | 839,283 us | +3.4% | 857,560 us |

Both scales are within 5%. Run-to-run noise at 10,000 people is about ±3%.

The first measurement, at commit 920131d, was +63% and +65%: the check built the whole balance sheet and flow matrix each tick. The check now sums only the row and flow totals in one pass; `balance_sheet` and `flows` still build the full matrices on demand.

In `growth_village` no worker holds labour at tick end, so capital counts 0 and the valuation is not exercised by this benchmark.
