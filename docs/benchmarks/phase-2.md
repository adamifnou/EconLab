# EconLab Phase 2 benchmark

## Machine

| | |
|---|---|
| Chip | Apple M2 |
| Memory | 16384 MiB |
| OS | macOS 15.7.5 |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Commit | ca38fee |
| Date | 2027-01-02 |

## Scenario

`growth_village(people)`: one adult per household, all aged 25 at the start; a bakery, a bank and a state; issued money, adjusting prices, population and business. Times are whole microseconds.

| Parameter | Value |
|---|---|
| Seed | 18 |
| Bread eaten per household per day | 3 |
| Starting wage, starting price | 75, 150 |
| Issued to the bakery per day | 10 |
| Ticks in a year | 360 |
| Wage change, price change per adjustment | 5, 5 |
| Business: invest, wear, founding, keep per hour | 25, 100, 100, 75 |
| Business: stake, close below | 750, 1 |
| Business: hours per capital, labour per capital | 8, 40 |
| Starting bakeries | one per 100 people, at least one, the k-th owned by household k |
| Each starting bakery's capital, money | 75, 45000 (capital x 8 x wage 75) |
| Age from 0: births, deaths per 100,000 a year; need; hours | 0, 200; 2; 0 |
| Age from 20: births, deaths per 100,000 a year; need; hours | 1500, 500; 3; 8 |
| Age from 65: births, deaths per 100,000 a year; need; hours | 0, 6000; 2; 0 |

### Scenario notes

The population is level over 50 years only because everyone starts at 25; each newborn has about 0.58 children, so in the long run it falls. Issued money grows linearly and piles up in households. Adults offer 8 hours but need 6, so wages and prices drift down toward their floor. The adjusting-prices mechanism still runs every tick. The village starts with one bakery per 100 people. Larger villages go through a start-up dip: at 10,000 people, unmet need briefly reaches about 80% around day 60 while wages hit their floor before prices do, recovering by day 120, with later dips near 40%, so the one-year tiers include it.

## Development

| SRS 19.1 field | Result |
|---|---|
| Agent count | 100 people |
| Tick duration | 360 ticks run; max 463 us |
| Median | 198 us |
| p95 | 215 us |
| Memory consumption | peak heap 262084 bytes |
| Checkpoint duration | save 154 us, load 390 us, size 36893 bytes, peak heap during save and load 424862 bytes |
| Sustained execution behaviour | see Decades |

## Initial target

| SRS 19.1 field | Result |
|---|---|
| Agent count | 1000 people |
| Tick duration | 360 ticks run; max 2504 us |
| Median | 2196 us |
| p95 | 2307 us |
| Memory consumption | peak heap 1868648 bytes |
| Checkpoint duration | save 934 us, load 2045 us, size 295365 bytes, peak heap during save and load 1992769 bytes |
| Sustained execution behaviour | see Decades |

## Medium

| SRS 19.1 field | Result |
|---|---|
| Agent count | 10000 people |
| Tick duration | 360 ticks run; max 25805 us |
| Median | 23000 us |
| p95 | 24520 us |
| Memory consumption | peak heap 24966508 bytes |
| Checkpoint duration | save 9082 us, load 19242 us, size 2894871 bytes, peak heap during save and load 23515705 bytes |
| Sustained execution behaviour | see Decades |

## Advanced

| SRS 19.1 field | Result |
|---|---|
| Agent count | 50000 people |
| Tick duration | 30 ticks run; max 133973 us |
| Median | 124896 us |
| p95 | 133905 us |
| Memory consumption | peak heap 114233295 bytes |
| Checkpoint duration | save 51392 us, load 99728 us, size 14412698 bytes, peak heap during save and load 101597644 bytes |
| Sustained execution behaviour | see Decades |

## Decades

10000 people, 50 years. Total tick time 373065093 us. A year is 360 ticks, so this is 18000 daily ticks (SRS 19.1 says 50 years of daily ticks; 50 x 365 = 18,250 is 1.4% more).

| Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 9297850 | 23072 | 24558 | 2970235 | 20064 | 216 | 7185 |
| 2 | 9300203 | 23153 | 24112 | 2977187 | 20124 | 373 | 5622 |
| 3 | 8191408 | 21161 | 23333 | 2978739 | 20170 | 475 | 4451 |
| 4 | 8090378 | 21029 | 22564 | 2981099 | 20213 | 623 | 4564 |
| 5 | 7701450 | 20855 | 21716 | 2992059 | 20283 | 727 | 4219 |
| 6 | 7148399 | 18389 | 21757 | 2993099 | 20332 | 835 | 4576 |
| 7 | 8082712 | 20472 | 22058 | 2995435 | 20394 | 955 | 4301 |
| 8 | 7299915 | 19336 | 22400 | 2995963 | 20454 | 1062 | 4254 |
| 9 | 7376129 | 19197 | 21761 | 2993963 | 20479 | 1201 | 4225 |
| 10 | 8445422 | 21502 | 22571 | 2991987 | 20496 | 1327 | 4390 |
| 11 | 7314561 | 19736 | 22345 | 2992411 | 20554 | 1446 | 4439 |
| 12 | 7975221 | 21057 | 22412 | 2994051 | 20616 | 1551 | 4200 |
| 13 | 7341120 | 19625 | 21869 | 2993851 | 20634 | 1678 | 4198 |
| 14 | 7962045 | 20753 | 22298 | 2993419 | 20694 | 1793 | 4481 |
| 15 | 7693784 | 20707 | 21970 | 2993931 | 20730 | 1908 | 3990 |
| 16 | 7636003 | 21121 | 21989 | 2994659 | 20793 | 2013 | 4252 |
| 17 | 7807570 | 20070 | 22075 | 3009179 | 20824 | 2133 | 4262 |
| 18 | 7499140 | 19739 | 22305 | 3009491 | 20881 | 2250 | 4419 |
| 19 | 7419505 | 20267 | 22564 | 3010291 | 20954 | 2343 | 4301 |
| 20 | 7511422 | 19756 | 22352 | 3009987 | 20971 | 2481 | 4306 |
| 21 | 7246416 | 18627 | 21895 | 3010547 | 21160 | 2591 | 4123 |
| 22 | 7433358 | 20167 | 22097 | 3012411 | 21361 | 2729 | 4550 |
| 23 | 7387652 | 19939 | 22321 | 3013475 | 21537 | 2836 | 4347 |
| 24 | 7873144 | 21538 | 23525 | 3014155 | 21699 | 2958 | 4431 |
| 25 | 6921555 | 16963 | 22481 | 3016083 | 21837 | 3098 | 4326 |
| 26 | 7803454 | 20901 | 22548 | 3015403 | 22017 | 3223 | 4299 |
| 27 | 7334424 | 18759 | 22648 | 3013939 | 22222 | 3330 | 4303 |
| 28 | 8233684 | 22023 | 23583 | 3017099 | 22408 | 3467 | 4341 |
| 29 | 7601286 | 19959 | 23007 | 3017643 | 22588 | 3580 | 4391 |
| 30 | 8226953 | 21856 | 23941 | 3020827 | 22757 | 3691 | 4336 |
| 31 | 8568160 | 23090 | 24237 | 3022187 | 22927 | 3818 | 4426 |
| 32 | 8585549 | 23126 | 24237 | 3024555 | 23114 | 3938 | 4230 |
| 33 | 8765506 | 23733 | 24520 | 3026835 | 23276 | 4046 | 4263 |
| 34 | 8861995 | 23958 | 24611 | 3031603 | 23464 | 4169 | 4061 |
| 35 | 8416648 | 23795 | 24750 | 3033851 | 23646 | 4303 | 4249 |
| 36 | 8766096 | 24006 | 25008 | 3035603 | 23811 | 4432 | 4300 |
| 37 | 8727514 | 23927 | 25486 | 3038691 | 24009 | 4551 | 4258 |
| 38 | 8300696 | 24478 | 25660 | 3041667 | 24180 | 4693 | 4297 |
| 39 | 8413140 | 22732 | 25321 | 3045051 | 24372 | 4818 | 4396 |
| 40 | 8752176 | 23541 | 25448 | 3046427 | 24526 | 4955 | 4342 |
| 41 | 5752716 | 15705 | 16585 | 3028139 | 23700 | 5964 | 4779 |
| 42 | 5602073 | 15369 | 16234 | 3014771 | 22920 | 6935 | 4838 |
| 43 | 5691737 | 15236 | 16942 | 3003987 | 22136 | 7937 | 4951 |
| 44 | 5446843 | 14884 | 15352 | 2992619 | 21459 | 8791 | 4485 |
| 45 | 5252148 | 14002 | 15147 | 2984195 | 20897 | 9537 | 4384 |
| 46 | 5178233 | 13839 | 14849 | 2976651 | 20294 | 10350 | 4442 |
| 47 | 5271675 | 14384 | 14953 | 2966683 | 19785 | 11066 | 4568 |
| 48 | 5389851 | 14255 | 15342 | 2958411 | 19345 | 11726 | 4744 |
| 49 | 5086668 | 14033 | 14538 | 2951315 | 18942 | 12328 | 4394 |
| 50 | 5079506 | 13860 | 14557 | 2944979 | 18567 | 12923 | 4292 |

## Wear

One business holding 10,000,000 units of capital at wear 50 in 100,000 (fastest of several runs).

| | Time |
|---|---|
| unit loop at 10,000,000 units | 150597 us |
| business wear step | 391 us |

speed-up: 385x (the target is at least 100x).

## UI responsiveness

not yet measurable: there is no UI (it comes in item 7).

## AC-20 verdict

- Time: 50 years at 10000 people took 374 s (rounded up) against the one-hour target (3,600 s): PASS.
- Memory: year 1 heap 2970235 bytes over 20064 living + 216 ended entities is 146 bytes per entity. By year 50, 11210 entities were added and heap grew 0 bytes (bound 1636660 bytes); living went from 20064 to 18567 (must stay within 50%): PASS.
- AC-20 overall (time and memory): PASS.

Tiers are measured results, not supported capacities (SRS 19.1).
