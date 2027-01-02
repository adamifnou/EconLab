# Budget of ticket 124's credit village

Ticket 124 adds `growth_village_with_bank`: `growth_village_with_accounting` plus a state-owned `lender` (the `bank` module, with collateral and the `asked` record). The ticket allows the village with the lender (`--bank`) at most +5% on the median tick against the village with accounting only (`--accounting`), at 10,000 and at 300,000 people, both from one commit. These are measured results, not supported capacities (SRS 19.1).

## Machine and conditions

| | |
|---|---|
| Commit | 03e8653 (both variants) |
| Date | 2027-01-02 |
| Chip | Apple M2, 16 GiB, macOS 15.7.5 |
| Build | `CARGO_BUILD_JOBS=4 cargo build --release -p econlab-bench` |
| Alone on the machine | yes; the runs one after another, nothing else running |

## Commands

1. `econlab-bench --accounting`, then `econlab-bench --bank`: every tier, including Medium (10,000 people, 360 days).
2. `econlab-bench --scale --accounting`, then `econlab-bench --scale --bank`: 300,000 people for 360 days.

## Results

| Median tick | `--accounting` | `--bank` | Change |
|---|---|---|---|
| 100 people | 220 us | 134 us | −39% (noise at this size) |
| 1,000 people | 2,398 us | 1,944 us | −19% (noise) |
| 10,000 people (Medium tier) | 25,354 us | 24,246 us | −4.4% |
| 50,000 people, 30 days | 141,205 us | 133,202 us | −5.7% |
| 300,000 people | 832,770 us | 854,055 us | +2.6% |

Within budget at both scales. The lender's own work is small: one lending pass and one request record a day over the bakeries, and servicing once a month. The lower `--bank` medians at small sizes are not a speed-up from the lender: runs of this length vary by several percent, and the two variants do not do the same work tick for tick, since credit changes the village's dynamics.
