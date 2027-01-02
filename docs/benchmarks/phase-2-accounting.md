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
| Tick duration | 360 ticks run; max 332 us |
| Median | 205 us |
| p95 | 254 us |
| Memory consumption | peak heap 264078 bytes |
| Checkpoint duration | save 189 us, load 452 us, size 37246 bytes, peak heap during save and load 429963 bytes |
| Sustained execution behaviour | see Decades |

## Initial target

| SRS 19.1 field | Result |
|---|---|
| Agent count | 1000 people |
| Tick duration | 360 ticks run; max 2973 us |
| Median | 2239 us |
| p95 | 2523 us |
| Memory consumption | peak heap 1870642 bytes |
| Checkpoint duration | save 891 us, load 1975 us, size 295718 bytes, peak heap during save and load 1997870 bytes |
| Sustained execution behaviour | see Decades |

## Medium

| SRS 19.1 field | Result |
|---|---|
| Agent count | 10000 people |
| Tick duration | 360 ticks run; max 29704 us |
| Median | 23632 us |
| p95 | 25773 us |
| Memory consumption | peak heap 24968502 bytes |
| Checkpoint duration | save 8992 us, load 19055 us, size 2895224 bytes, peak heap during save and load 23520806 bytes |
| Sustained execution behaviour | see Decades |

## Advanced

| SRS 19.1 field | Result |
|---|---|
| Agent count | 50000 people |
| Tick duration | 30 ticks run; max 173789 us |
| Median | 130979 us |
| p95 | 144934 us |
| Memory consumption | peak heap 114235289 bytes |
| Checkpoint duration | save 48319 us, load 102489 us, size 14413051 bytes, peak heap during save and load 101602745 bytes |
| Sustained execution behaviour | see Decades |

## Decades

10000 people, 50 years. Total tick time 380670540 us. A year is 360 ticks, so this is 18000 daily ticks (SRS 19.1 says 50 years of daily ticks; 50 x 365 = 18,250 is 1.4% more).

| Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 9584936 | 23870 | 25421 | 2972229 | 20064 | 216 | 7185 |
| 2 | 9595045 | 23872 | 24971 | 2979181 | 20124 | 373 | 5622 |
| 3 | 8430885 | 21810 | 24250 | 2980733 | 20170 | 475 | 4451 |
| 4 | 8292994 | 21631 | 23150 | 2983093 | 20213 | 623 | 4564 |
| 5 | 7874800 | 21445 | 22360 | 2994053 | 20283 | 727 | 4219 |
| 6 | 7410242 | 18890 | 22648 | 2995093 | 20332 | 835 | 4576 |
| 7 | 8282019 | 21038 | 22616 | 2997429 | 20394 | 955 | 4301 |
| 8 | 7297706 | 19366 | 22442 | 2997957 | 20454 | 1062 | 4254 |
| 9 | 7565420 | 19821 | 22421 | 2995957 | 20479 | 1201 | 4225 |
| 10 | 8644000 | 22033 | 23378 | 2993981 | 20496 | 1327 | 4390 |
| 11 | 7434521 | 20055 | 22932 | 2994405 | 20554 | 1446 | 4439 |
| 12 | 8161106 | 21614 | 22810 | 2996045 | 20616 | 1551 | 4200 |
| 13 | 7509268 | 20117 | 22678 | 2995845 | 20634 | 1678 | 4198 |
| 14 | 8172518 | 21370 | 23004 | 2995413 | 20694 | 1793 | 4481 |
| 15 | 7861574 | 21377 | 22541 | 2995925 | 20730 | 1908 | 3990 |
| 16 | 7801425 | 21710 | 22589 | 2996653 | 20793 | 2013 | 4252 |
| 17 | 8062744 | 20638 | 23633 | 3011173 | 20824 | 2133 | 4262 |
| 18 | 7694735 | 20505 | 23116 | 3011485 | 20881 | 2250 | 4419 |
| 19 | 7561758 | 20549 | 23045 | 3012285 | 20954 | 2343 | 4301 |
| 20 | 7688320 | 20449 | 23120 | 3011981 | 20971 | 2481 | 4306 |
| 21 | 7416694 | 19163 | 22575 | 3012541 | 21160 | 2591 | 4123 |
| 22 | 7594702 | 20669 | 22861 | 3014405 | 21361 | 2729 | 4550 |
| 23 | 7543672 | 20471 | 23004 | 3015469 | 21537 | 2836 | 4347 |
| 24 | 7967285 | 21895 | 23562 | 3016149 | 21699 | 2958 | 4431 |
| 25 | 7113119 | 17246 | 23273 | 3018077 | 21837 | 3098 | 4326 |
| 26 | 8010117 | 21718 | 23429 | 3017397 | 22017 | 3223 | 4299 |
| 27 | 7523470 | 19356 | 23391 | 3015933 | 22222 | 3330 | 4303 |
| 28 | 8398745 | 22344 | 23994 | 3019093 | 22408 | 3467 | 4341 |
| 29 | 7721245 | 20201 | 23604 | 3019637 | 22588 | 3580 | 4391 |
| 30 | 8321283 | 22140 | 24328 | 3022821 | 22757 | 3691 | 4336 |
| 31 | 8745856 | 23611 | 24866 | 3024181 | 22927 | 3818 | 4426 |
| 32 | 8647553 | 23566 | 24625 | 3026549 | 23114 | 3938 | 4230 |
| 33 | 8999704 | 24139 | 25285 | 3028829 | 23276 | 4046 | 4263 |
| 34 | 8936926 | 24390 | 25095 | 3033597 | 23464 | 4169 | 4061 |
| 35 | 8570517 | 24319 | 25306 | 3035845 | 23646 | 4303 | 4249 |
| 36 | 8969504 | 24621 | 25937 | 3037597 | 23811 | 4432 | 4300 |
| 37 | 8838130 | 24226 | 25830 | 3040685 | 24009 | 4551 | 4258 |
| 38 | 8445463 | 24725 | 26280 | 3043661 | 24180 | 4693 | 4297 |
| 39 | 8529228 | 23117 | 25896 | 3047045 | 24372 | 4818 | 4396 |
| 40 | 8929660 | 24062 | 26349 | 3048421 | 24526 | 4955 | 4342 |
| 41 | 5807521 | 15952 | 16628 | 3030133 | 23700 | 5964 | 4779 |
| 42 | 5643797 | 15525 | 16253 | 3016765 | 22920 | 6935 | 4838 |
| 43 | 5671666 | 15449 | 16207 | 3005981 | 22136 | 7937 | 4951 |
| 44 | 5544654 | 15117 | 15710 | 2994613 | 21459 | 8791 | 4485 |
| 45 | 5331520 | 14192 | 15458 | 2986189 | 20897 | 9537 | 4384 |
| 46 | 5265875 | 14056 | 15234 | 2978645 | 20294 | 10350 | 4442 |
| 47 | 5343024 | 14614 | 15177 | 2968677 | 19785 | 11066 | 4568 |
| 48 | 5435663 | 14537 | 15467 | 2960405 | 19345 | 11726 | 4744 |
| 49 | 5197787 | 14400 | 14846 | 2953309 | 18942 | 12328 | 4394 |
| 50 | 5280144 | 14352 | 15915 | 2946973 | 18567 | 12923 | 4292 |

## Wear

One business holding 10,000,000 units of capital at wear 50 in 100,000 (fastest of several runs).

| | Time |
|---|---|
| unit loop at 10,000,000 units | 150275 us |
| business wear step | 377 us |

speed-up: 398x (the target is at least 100x).

## UI responsiveness

not yet measurable: there is no UI (it comes in item 7).

## AC-20 verdict

- Time: 50 years at 10000 people took 381 s (rounded up) against the one-hour target (3,600 s): PASS.
- Memory: year 1 heap 2972229 bytes over 20064 living + 216 ended entities is 146 bytes per entity. By year 50, 11210 entities were added and heap grew 0 bytes (bound 1636660 bytes); living went from 20064 to 18567 (must stay within 50%): PASS.
- AC-20 overall (time and memory): PASS.

Tiers are measured results, not supported capacities (SRS 19.1).
