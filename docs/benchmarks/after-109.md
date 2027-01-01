# Budget of ticket 109's change to `issued_money`

Ticket 109 makes `issued_money`'s supply check sum over every issuer named at install. That check runs on every transaction, so the ticket allows `growth_village` without the bank at most +3% on the median tick at 300,000 people, and within the ±3% noise at 10,000, on the branch against `develop`. These are measured results, not supported capacities (SRS 19.1).

## Machine and conditions

| | |
|---|---|
| Branch commit | 473282c (the code is unchanged since, up to the review fixes) |
| `develop` commit | 1ac58d6 |
| Date | 2027-01-01 |
| Chip | Apple M2, 16 GiB |
| Build | `CARGO_BUILD_JOBS=4 cargo build --release -p econlab-bench`, in each tree |
| Alone on the machine | yes; the runs one after another, nothing else running |

## Commands

1. `econlab-bench`: every tier plus 10,000 people for 50 years.
2. `econlab-bench --scale`: 300,000 people for 360 days.

## Results

| Median tick | `develop` | Branch | Change |
|---|---|---|---|
| 100 people | 194 us | 199 us | +2.6% (noise) |
| 1,000 people | 2,209 us | 2,195 us | −0.6% |
| 10,000 people (Medium tier) | 23,276 us | 23,056 us | −0.9% |
| 50,000 people, 30 days | 128,787 us | 128,068 us | −0.6% |
| 300,000 people | 811,935 us | 809,134 us | −0.3% |

Within budget at both scales. The new map in the check is built only when an issuer's total changes, so ordinary payments cost as before.
