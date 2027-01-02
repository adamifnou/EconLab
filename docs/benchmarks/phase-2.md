# EconLab Phase 2 benchmark

## Machine

| | |
|---|---|
| Chip | Apple M2 |
| Memory | 16384 MiB |
| OS | macOS 15.7.5 |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Commit | 1ffa336 |
| Date | 2026-12-12 |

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
| Tick duration | 360 ticks run; max 385 us |
| Median | 185 us |
| p95 | 209 us |
| Memory consumption | peak heap 278412 bytes |
| Checkpoint duration | save 174 us, load 419 us, size 47498 bytes, peak heap during save and load 345263 bytes |
| Sustained execution behaviour | see Decades |

## Initial target

| SRS 19.1 field | Result |
|---|---|
| Agent count | 1000 people |
| Tick duration | 360 ticks run; max 3706 us |
| Median | 1984 us |
| p95 | 2218 us |
| Memory consumption | peak heap 2072612 bytes |
| Checkpoint duration | save 1118 us, load 3119 us, size 408412 bytes, peak heap during save and load 2496374 bytes |
| Sustained execution behaviour | see Decades |

## Medium

| SRS 19.1 field | Result |
|---|---|
| Agent count | 10000 people |
| Tick duration | 360 ticks run; max 29018 us |
| Median | 21087 us |
| p95 | 23247 us |
| Memory consumption | peak heap 27558832 bytes |
| Checkpoint duration | save 12371 us, load 26643 us, size 4039833 bytes, peak heap during save and load 30877799 bytes |
| Sustained execution behaviour | see Decades |

## Advanced

| SRS 19.1 field | Result |
|---|---|
| Agent count | 50000 people |
| Tick duration | 30 ticks run; max 154996 us |
| Median | 114800 us |
| p95 | 139226 us |
| Memory consumption | peak heap 125911379 bytes |
| Checkpoint duration | save 68825 us, load 129239 us, size 20191865 bytes, peak heap during save and load 136266631 bytes |
| Sustained execution behaviour | see Decades |

## Decades

10000 people, 50 years. Total tick time 462382370 us. A year is 360 ticks, so this is 18000 daily ticks (SRS 19.1 says 50 years of daily ticks; 50 x 365 = 18,250 is 1.4% more).

| Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 8563850 | 21083 | 23111 | 5583751 | 20164 | 126 | 8491 |
| 2 | 8646833 | 21321 | 23180 | 5590871 | 20284 | 222 | 6989 |
| 3 | 8671974 | 21410 | 23181 | 5591151 | 20305 | 344 | 6829 |
| 4 | 8692163 | 21543 | 23471 | 5588711 | 20350 | 484 | 6991 |
| 5 | 9089336 | 21618 | 27127 | 5599671 | 20418 | 584 | 6988 |
| 6 | 8848549 | 21720 | 24053 | 5601895 | 20494 | 666 | 7059 |
| 7 | 8810497 | 21646 | 23699 | 5604423 | 20488 | 857 | 6920 |
| 8 | 9030360 | 21912 | 24438 | 5606031 | 20573 | 948 | 6971 |
| 9 | 8769944 | 21633 | 23848 | 5597239 | 20539 | 1158 | 7089 |
| 10 | 8683326 | 21535 | 23253 | 5598639 | 20568 | 1293 | 6937 |
| 11 | 8730794 | 21564 | 23368 | 5602007 | 20660 | 1418 | 7002 |
| 12 | 8816272 | 21656 | 24139 | 5621487 | 20800 | 1511 | 7166 |
| 13 | 8722882 | 21667 | 23546 | 5626455 | 20800 | 1726 | 6998 |
| 14 | 8745836 | 21619 | 23597 | 5625679 | 20974 | 1833 | 7268 |
| 15 | 8973792 | 21992 | 23986 | 5645231 | 21144 | 1969 | 7176 |
| 16 | 8954484 | 22193 | 24115 | 5663591 | 21093 | 2387 | 7562 |
| 17 | 9149373 | 22590 | 24841 | 5671423 | 21131 | 2720 | 7714 |
| 18 | 9159484 | 22679 | 24502 | 5674255 | 21459 | 2914 | 7708 |
| 19 | 9482402 | 23526 | 25475 | 5764615 | 21824 | 3174 | 8113 |
| 20 | 9713387 | 23952 | 25986 | 5768159 | 21952 | 3790 | 8777 |
| 21 | 9949695 | 24750 | 26676 | 5768311 | 22154 | 4629 | 9581 |
| 22 | 9882555 | 24620 | 26570 | 5953591 | 22178 | 5750 | 9663 |
| 23 | 10086496 | 25127 | 27260 | 5951287 | 22252 | 6703 | 10151 |
| 24 | 9852030 | 24547 | 26651 | 5957207 | 22542 | 7444 | 8809 |
| 25 | 10014561 | 24911 | 26932 | 5973847 | 22843 | 8038 | 8958 |
| 26 | 10388988 | 25862 | 27781 | 5956015 | 23317 | 8450 | 9462 |
| 27 | 10066940 | 25027 | 27612 | 5950711 | 23004 | 9624 | 9126 |
| 28 | 10215297 | 25346 | 27534 | 7273343 | 23241 | 10273 | 8977 |
| 29 | 10392564 | 25815 | 28133 | 7261103 | 23050 | 11265 | 9041 |
| 30 | 10218444 | 25503 | 27618 | 7277559 | 23546 | 11610 | 8641 |
| 31 | 10542514 | 26269 | 28377 | 7294215 | 23649 | 12332 | 9624 |
| 32 | 10548773 | 26272 | 28333 | 7287887 | 24076 | 12707 | 8925 |
| 33 | 10669285 | 26428 | 28938 | 7279063 | 24023 | 13563 | 9286 |
| 34 | 10666541 | 26610 | 28630 | 7301543 | 24525 | 13894 | 8851 |
| 35 | 10821064 | 27069 | 29256 | 7264255 | 23871 | 15363 | 9628 |
| 36 | 11488203 | 27088 | 36449 | 7298855 | 24368 | 15695 | 8721 |
| 37 | 10973921 | 27077 | 30871 | 7276231 | 24429 | 16448 | 9027 |
| 38 | 11234296 | 27300 | 32319 | 7309527 | 24805 | 16830 | 8835 |
| 39 | 11551460 | 28614 | 32165 | 7299487 | 24842 | 17521 | 8792 |
| 40 | 12295133 | 29408 | 40884 | 7295383 | 24917 | 18079 | 8535 |
| 41 | 8206419 | 20197 | 30430 | 7260271 | 23993 | 19974 | 8914 |
| 42 | 8230017 | 19801 | 33913 | 7244839 | 23178 | 21710 | 7644 |
| 43 | 7115426 | 18652 | 21376 | 7828607 | 22372 | 23410 | 7439 |
| 44 | 7072997 | 18337 | 20955 | 7834959 | 21896 | 24741 | 7019 |
| 45 | 6857086 | 17983 | 20186 | 7825039 | 21336 | 26108 | 7183 |
| 46 | 7027328 | 18007 | 20491 | 7806567 | 20601 | 27716 | 7448 |
| 47 | 7310590 | 17773 | 23224 | 7788207 | 20080 | 29106 | 7229 |
| 48 | 6822659 | 17159 | 20469 | 7793367 | 19707 | 30335 | 7154 |
| 49 | 6824117 | 17468 | 20191 | 7796247 | 19502 | 31372 | 7380 |
| 50 | 6801433 | 17258 | 19948 | 8230263 | 19013 | 32749 | 7623 |

## UI responsiveness

not yet measurable: there is no UI (it comes in item 7).

## AC-20 verdict

- Time: 50 years at 10000 people took 463 s (rounded up) against the one-hour target (3,600 s): PASS.
- Memory: year 1 heap 5583751 bytes over 20164 living + 126 ended entities is 275 bytes per entity. By year 50, 31472 entities were added and heap grew 2646512 bytes (bound 8654800 bytes); living went from 20164 to 19013 (must stay within 50%): PASS.
- AC-20 overall (time and memory): PASS.

Tiers are measured results, not supported capacities (SRS 19.1).
