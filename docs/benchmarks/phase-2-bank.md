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
| Tick duration | 360 ticks run; max 262 us |
| Median | 134 us |
| p95 | 232 us |
| Memory consumption | peak heap 262737 bytes |
| Checkpoint duration | save 166 us, load 442 us, size 40404 bytes, peak heap during save and load 457951 bytes |
| Sustained execution behaviour | see Decades |

## Initial target

| SRS 19.1 field | Result |
|---|---|
| Agent count | 1000 people |
| Tick duration | 360 ticks run; max 2721 us |
| Median | 1919 us |
| p95 | 2318 us |
| Memory consumption | peak heap 1788781 bytes |
| Checkpoint duration | save 960 us, load 2057 us, size 299661 bytes, peak heap during save and load 2036593 bytes |
| Sustained execution behaviour | see Decades |

## Medium

| SRS 19.1 field | Result |
|---|---|
| Agent count | 10000 people |
| Tick duration | 360 ticks run; max 28773 us |
| Median | 24044 us |
| p95 | 25318 us |
| Memory consumption | peak heap 25007769 bytes |
| Checkpoint duration | save 9050 us, load 18835 us, size 2903922 bytes, peak heap during save and load 23572920 bytes |
| Sustained execution behaviour | see Decades |

## Advanced

| SRS 19.1 field | Result |
|---|---|
| Agent count | 50000 people |
| Tick duration | 30 ticks run; max 140667 us |
| Median | 132410 us |
| p95 | 139635 us |
| Memory consumption | peak heap 114331945 bytes |
| Checkpoint duration | save 48821 us, load 97675 us, size 14417688 bytes, peak heap during save and load 101666326 bytes |
| Sustained execution behaviour | see Decades |

## Decades

10000 people, 50 years. Total tick time 386955135 us. A year is 360 ticks, so this is 18000 daily ticks (SRS 19.1 says 50 years of daily ticks; 50 x 365 = 18,250 is 1.4% more).

| Year | Wall us | Median us | p95 us | Live heap bytes | Living | Ended | Events |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 9701720 | 24149 | 25468 | 2990635 | 20060 | 248 | 7276 |
| 2 | 9030320 | 22609 | 24487 | 2997971 | 20127 | 383 | 4961 |
| 3 | 7887416 | 21666 | 22759 | 2999523 | 20171 | 486 | 4316 |
| 4 | 8156675 | 21817 | 22753 | 3001883 | 20215 | 617 | 4348 |
| 5 | 7742445 | 21341 | 23359 | 3003819 | 20279 | 717 | 4504 |
| 6 | 8285244 | 21967 | 23117 | 3004667 | 20327 | 814 | 4182 |
| 7 | 7995143 | 22035 | 23249 | 3006811 | 20391 | 922 | 4355 |
| 8 | 7919175 | 21681 | 22946 | 3016747 | 20453 | 1022 | 4215 |
| 9 | 8035887 | 21435 | 23830 | 3014267 | 20472 | 1159 | 4436 |
| 10 | 8106013 | 21290 | 22986 | 3012875 | 20495 | 1278 | 4325 |
| 11 | 7559948 | 20563 | 22681 | 3013299 | 20548 | 1396 | 4197 |
| 12 | 7535913 | 19935 | 22927 | 3014747 | 20615 | 1489 | 4087 |
| 13 | 7827725 | 20636 | 22800 | 3014547 | 20630 | 1620 | 4256 |
| 14 | 8335608 | 21918 | 23396 | 3014307 | 20692 | 1735 | 4425 |
| 15 | 7865734 | 21670 | 23136 | 3014523 | 20727 | 1849 | 4267 |
| 16 | 8049728 | 21896 | 23275 | 3015251 | 20790 | 1950 | 4366 |
| 17 | 8390870 | 22270 | 24095 | 3011723 | 20822 | 2072 | 4265 |
| 18 | 7978637 | 21979 | 23200 | 3012035 | 20881 | 2189 | 4186 |
| 19 | 7610847 | 20664 | 22912 | 3012731 | 20960 | 2275 | 4229 |
| 20 | 7814436 | 22112 | 23370 | 3011835 | 20977 | 2409 | 4176 |
| 21 | 8352022 | 21790 | 22997 | 3012587 | 21164 | 2521 | 4371 |
| 22 | 7790712 | 21050 | 23078 | 3032987 | 21361 | 2665 | 4414 |
| 23 | 7827086 | 22304 | 23373 | 3033947 | 21534 | 2777 | 4400 |
| 24 | 8208046 | 21943 | 23974 | 3034819 | 21702 | 2896 | 4359 |
| 25 | 8282246 | 22988 | 23745 | 3036963 | 21833 | 3039 | 4145 |
| 26 | 7619995 | 18957 | 23706 | 3036507 | 22019 | 3151 | 4207 |
| 27 | 7365107 | 18456 | 23461 | 3035531 | 22227 | 3262 | 4234 |
| 28 | 8440387 | 21993 | 24623 | 3037883 | 22411 | 3393 | 4479 |
| 29 | 9016701 | 23565 | 24789 | 3038523 | 22596 | 3506 | 4440 |
| 30 | 8458412 | 22713 | 24550 | 3041099 | 22764 | 3617 | 4375 |
| 31 | 8941616 | 23943 | 25126 | 3042355 | 22928 | 3758 | 4483 |
| 32 | 8517113 | 24086 | 25350 | 3044123 | 23124 | 3878 | 4373 |
| 33 | 9340158 | 24397 | 25738 | 3047419 | 23283 | 3997 | 4630 |
| 34 | 8552240 | 22286 | 25611 | 3052179 | 23472 | 4121 | 4531 |
| 35 | 9315813 | 24333 | 26395 | 3053619 | 23651 | 4258 | 4852 |
| 36 | 8446083 | 22596 | 25895 | 3055179 | 23811 | 4386 | 4426 |
| 37 | 8907096 | 23854 | 26025 | 3058259 | 24005 | 4515 | 4367 |
| 38 | 9096477 | 25436 | 26358 | 3061227 | 24179 | 4668 | 4280 |
| 39 | 8488984 | 21837 | 25885 | 3063699 | 24377 | 4787 | 4417 |
| 40 | 9312453 | 24245 | 27020 | 3064371 | 24525 | 4927 | 4293 |
| 41 | 5761460 | 15752 | 16666 | 3045667 | 23694 | 5935 | 4761 |
| 42 | 5750450 | 15596 | 16218 | 3033115 | 22908 | 6907 | 4545 |
| 43 | 5613926 | 15574 | 16199 | 3021019 | 22129 | 7899 | 4463 |
| 44 | 5657322 | 15206 | 15705 | 3010339 | 21448 | 8762 | 4253 |
| 45 | 5580753 | 15085 | 15775 | 3002523 | 20888 | 9519 | 4656 |
| 46 | 5474510 | 14870 | 15543 | 2995291 | 20293 | 10330 | 4437 |
| 47 | 5526640 | 14852 | 15785 | 2986619 | 19781 | 11047 | 4676 |
| 48 | 5259684 | 14359 | 15163 | 2978139 | 19332 | 11717 | 4370 |
| 49 | 5072587 | 13489 | 15201 | 2969827 | 18924 | 12330 | 4328 |
| 50 | 5149572 | 13866 | 14782 | 2963795 | 18545 | 12921 | 4148 |

## Wear

One business holding 10,000,000 units of capital at wear 50 in 100,000 (fastest of several runs).

| | Time |
|---|---|
| unit loop at 10,000,000 units | 150335 us |
| business wear step | 377 us |

speed-up: 398x (the target is at least 100x).

## UI responsiveness

not yet measurable: there is no UI (it comes in item 7).

## AC-20 verdict

- Time: 50 years at 10000 people took 387 s (rounded up) against the one-hour target (3,600 s): PASS.
- Memory: year 1 heap 2990635 bytes over 20060 living + 248 ended entities is 147 bytes per entity. By year 50, 11158 entities were added and heap grew 0 bytes (bound 1640226 bytes); living went from 20060 to 18545 (must stay within 50%): PASS.
- AC-20 overall (time and memory): PASS.

Tiers are measured results, not supported capacities (SRS 19.1).
