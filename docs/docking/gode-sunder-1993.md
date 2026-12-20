# Docking protocol: Gode and Sunder (1993), pre-registered

Ticket 34. Status: draft for the economist's review. Once approved it is frozen. Later changes are dated entries in section 10 (deviations log), never silent edits.

Page numbers are journal pages (PDF page = journal page − 117; PDF page 1 is the JSTOR cover). Quotes are short. Figures and tables are described in words and numbers, not copied.

## 1. Source and scope

- **Paper:** Gode, D. K., Sunder, S. (1993), "Allocative efficiency of markets with zero-intelligence traders: market as a partial substitute for individual rationality", *Journal of Political Economy* 101(1), 119–137.
- **Local copy:** `docs/docking/sources/gode-sunder-1993.pdf`. It is git-ignored on purpose. Do not commit it or copy it anywhere inside the repo.
- **What this document is:** a transcription of the model, the digitised schedules with their checks, the published results, the gaps in the paper and how we fill them, the period-end rule, the exact efficiency and dispersion measures, and the pre-registered tests.
- **What it is not:** a replication. Later tickets build the manifest and run the tests.
- **SRS:** 9.1 (the double auction is an initial mechanism), 9.2 (a market profile must define participants, order submission, matching, price formation, settlement and unfilled-order disposition; sections 2 and 3 below fill each), 17.3 (multiple seeds, paired-seed comparisons, percentiles and intervals; section 9), 2.2 (every mechanism is declared, nothing is introduced silently; section 5 lists every filled gap).

### Checks of the ticket's recall

The ticket agrees with the paper except C6. These items are added, sharpened or corrected.

| # | Item | Paper |
|---|---|---|
| C1 | Table 3 has a human row the ticket omits | 18.67, 28.74, 8.23, 15.37, 30.69 (p.134) |
| C2 | fn 5 values | Spearman rank correlation, average: ZI-C .74, ZI-U .42, human .52 (p.131) |
| C3 | Order of units inside a trader | fn 5 says "higher-value/lower-cost units of a given trader must be traded first" (p.131). This pins ambiguity A8. |
| C4 | Fig 6 is an average over the six periods | "averaged across the six periods of a market" (p.129). This pins ambiguity A12. |
| C5 | The schedules were drawn as steps of six units | Every step in Figs 1–4 is as wide as the number of traders on that side (section 3). |
| C6 | Ticket A1 says the split "matters for Table 3 but not for efficiency" | Corrected: ZI-U efficiency is split-free, ZI-C efficiency is not (section 3.2). |

## 2. Model transcription

### 2.1 Traders (p.121, §I; ZI rules p.123)

- Twelve traders per market: six buyers, six sellers (p.122, "12 traders, equally divided"; p.121, "12 identical ZI traders").
- A ZI buyer draws bids and a ZI seller draws asks, "independently, identically, and uniformly" over the integers 1 to 200, each with probability 1/200 (p.121).
- A ZI trader "has no intelligence, does not seek or maximize profits, and does not observe, remember, or learn" (p.121).
- **ZI-C** (budget constraint, p.123): a bid above the redemption value or an ask below the cost is invalid and "ignored by the market". The text then says the support of bids "was restricted between one and the redemption value of the bidder", and asks between the seller's cost and 200.
- **ZI-U** (p.123): the constraint is removed. Bids and asks range over 1–200 "without regard to" values and costs. Money-losing trades are allowed.

### 2.2 Market (pp.121–122, §II)

- Double auction. Buyers enter bids, sellers enter asks. "If bids and asks match or cross, a binding transaction occurs" (p.122).
- Three simplifications (p.122): every bid, ask and transaction is for a single unit; a transaction cancels every unaccepted bid and offer; when a bid and an ask cross, the price is the earlier of the two.
- Buyers "can subsequently raise the bid" (p.122). The paper states no other improvement rule (ambiguity A2).
- Values: Smith's induced-value mechanism (p.122). A buyer holds the right to buy "one or more units", with redemption value v_i for unit i and profit v_i − p_i. A seller has cost c_i and profit p_i − c_i, with no fixed costs. Every trader must trade unit i before unit i+1 (p.122).
- Endowments are the same in all six periods of a market (p.123).
- Six periods per market, 30 seconds each for machine traders, 4 minutes for humans, "to allow sufficient time for trading" (p.122).
- Software: Market-2001, at Carnegie Mellon's Laboratory for Market Design (p.121). Its machine-trader arrival process is not described (A4).

### 2.3 Markets (§III, pp.123–128)

- Five markets, chosen "to yield a broad range of equilibrium prices (from 69 in market 2 to 170 in market 4) and volumes (from 6 in market 3 to 24 in market 1)" (pp.123–124).
- "In all cases a unique equilibrium price existed" (p.124).
- Market 5 places "costs and redemption values of all the units of several buyers and sellers ... just beyond the equilibrium point" (p.125, main text; fn 4 credits Plott for the design).
- fn 3 (p.124): the human sessions had an extra buyer in markets 1 and 2 and an extra seller in markets 3 and 4. We use the machine-trader schedules, the top and middle left panels of Figs 1–5. The human panels (bottom left) are not used.
- Schedules exist only as graphs (Figs 1 to 5 on pp.124, 125, 126, 127, 128). Section 3 digitises them.

## 3. Schedules (A1)

### 3.1 Method

1. Each ZI left panel (Figs 1–5, top and middle, which are identical) was rendered from the PDF's embedded 3,296-pixel scan. The y axis runs 0–200 between the frame lines. The x axis is quantity.
2. The quantity scale was found from the tick marks and the step edges. Steps in Figs 1–4 are exactly as wide as the number of traders on one side (6 units). The axes run to 40 units (markets 1, 2, 5) and 18 (market 3, ticks every 2) and 30 (market 4, ticks every 5).
3. Each plateau's centre line was read in pixels and converted to price. Readings are good to about ±0.5 price units, and up to ±1.4 in the worst cases. The scan is a 1-bit image, coarsely rasterised, with thick lines.
4. The equilibrium price was also read from the solid horizontal line in the right-hand price panels, which have their own frame.
5. Readings were rounded to integers. Where ±1 cannot be resolved from pixels, the integer was chosen by these rules, in order:
   - it keeps the paper's stated equilibrium price (69 in market 2, 170 in market 4);
   - the "connector" step (see below) has demand equal to supply, so the equilibrium price is unique (p.124);
   - it reproduces the ZI-U row of Table 2 to 0.1 pp (check b below);
   - it stays closest to the reading.

   Note the consequence. For markets 3, 4 and 5 check (b) was used to choose between pixel-equivalent integers, so for those three markets the Table 2 ZI-U row is not an independent test of the transcription. It is still a test of the structure (step counts, equal side totals, uniqueness). Markets 1 and 2 follow a design regularity described below and matched without adjustment. The match claims in 3.4(b) hold by construction in markets 3–5.
6. Never was a value adjusted to fit a ZI-C result.

**Drawing convention seen in every market.** After the last intramarginal step the two curves meet in a one-step "connector" at the equilibrium price (demand equals supply, so those units have zero surplus and make the equilibrium price unique). Then comes the "tail": extramarginal units with demand below and supply above the equilibrium price.

**Design regularity in markets 1 and 2.** Per step, demand minus supply falls by 17: 68, 51, 34, 17, 0, −17. Market 1 has demand falling 5 per step and supply rising 12. Market 2 is the mirror: demand falling 12 and supply rising 5.

### 3.2 Per-trader, per-unit schedules (integers)

Every trader's units are listed in trading order: buyers from the highest value down, sellers from the lowest cost up (A8). "B1–B6" means six identical rows. Units are numbered left to right.

**Split chosen for markets 1–4 (step = unit rank).** Each step is exactly six units wide, which equals the number of traders on a side. Each trader holds one unit at every step, so all six buyers are identical and all six sellers are identical. Why: it is the standard induced-value design (identical endowments), it needs no assumption beyond the figure, and it makes "trade unit i before i+1" bite. The alternative, one whole step per trader (a trader holding six units at one value), gives wildly unequal traders and is not supported by "one or more units" (p.122). The split cannot change ZI-U efficiency (all totals are the same), but it does change ZI-C efficiency and profit dispersion. Economist's pre-registration simulation (4,000 periods per row, s.e. at most 0.02 pp; Table 2 in brackets): market 1 rank split 99.9, step split 98.9 [99.9].

**Split chosen for market 5.** The paper says "all the units of several buyers and sellers" lie just beyond the margin (p.125, main text). So: three buyers and three sellers hold the units on the sloping part (17 units each side, dealt round-robin in value order), and the other three buyers and three sellers hold the tail units (19 each side, dealt 7, 6, 6). "Several" is not quantified; three of six is the simplest reading. Same simulation, market 5 ZI-C efficiency: 3-and-3 97.3, 2-and-4 96.1 [97.1]. A 6-way round-robin (99.1) is excluded: it gives every trader some intramarginal units, which contradicts p.125.

**Market 1** (6 units per trader; equilibrium price 82, volume 24)

| Trader | u1 | u2 | u3 | u4 | u5 | u6 |
|---|---|---|---|---|---|---|
| B1–B6 (values) | 102 | 97 | 92 | 87 | 82 | 77 |
| S1–S6 (costs) | 34 | 46 | 58 | 70 | 82 | 94 |

**Market 2** (6 units per trader; equilibrium price 69, volume 24)

| Trader | u1 | u2 | u3 | u4 | u5 | u6 |
|---|---|---|---|---|---|---|
| B1–B6 (values) | 117 | 105 | 93 | 81 | 69 | 57 |
| S1–S6 (costs) | 49 | 54 | 59 | 64 | 69 | 74 |

**Market 3** (3 units per trader; equilibrium price 95, volume 6)

| Trader | u1 | u2 | u3 |
|---|---|---|---|
| B1–B6 (values) | 133 | 95 | 90 |
| S1–S6 (costs) | 90 | 95 | 100 |

**Market 4** (5 units per trader; equilibrium price 170, volume 12)

| Trader | u1 | u2 | u3 | u4 | u5 |
|---|---|---|---|---|---|
| B1–B6 (values) | 180 | 175 | 170 | 164 | 159 |
| S1–S6 (costs) | 90 | 140 | 170 | 190 | 197 |

**Market 5** (equilibrium price 128, volume 16). The sloping part is value 162 − 2k and cost 94 + 2k for unit rank k = 1..17. Rank 17 is the zero-surplus connector (128 against 128).

| Trader | Units, in trading order |
|---|---|
| B1 (6) | 160, 154, 148, 142, 136, 130 |
| B2 (6) | 158, 152, 146, 140, 134, 128 |
| B3 (5) | 156, 150, 144, 138, 132 |
| B4 (7) | 126 × 7 |
| B5 (6) | 126 × 6 |
| B6 (6) | 126 × 6 |
| S1 (6) | 96, 102, 108, 114, 120, 126 |
| S2 (6) | 98, 104, 110, 116, 122, 128 |
| S3 (5) | 100, 106, 112, 118, 124 |
| S4 (7) | 130 × 7 |
| S5 (6) | 130 × 6 |
| S6 (6) | 130 × 6 |

### 3.3 Raw readings against chosen integers

Raw readings are frame-calibrated centre lines, in price units. "Right" is the equilibrium line read from the right-hand price panels.

| Market | Side | Raw readings (steps in order) | Chosen |
|---|---|---|---|
| 1 | demand | 102.0, 97.0, 92.0, 86.6, 83.4, 78.0 | 102, 97, 92, 87, 82, 77 |
| 1 | supply | 34.2, 46.4, 58.0, 69.5, 83.4, 95.0 | 34, 46, 58, 70, 82, 94 |
| 1 | eq price | left panel 83.4, right 81.7 | 82 |
| 2 | demand | 117.3, 105.4, 93.5, 82.0, 69.7, 58.0 | 117, 105, 93, 81, 69, 57 |
| 2 | supply | 49.4, 54.6, 59.5, 65.0, 69.7, 75.0 | 49, 54, 59, 64, 69, 74 |
| 2 | eq price | left 69.7, right 69.4, paper 69 (p.123) | 69 |
| 3 | demand | 134.0, 94.8, 90.0 | 133, 95, 90 |
| 3 | supply | 90.0, 94.8, 99.9 | 90, 95, 100 |
| 3 | eq price | left 94.8, right 94.8 | 95 |
| 4 | demand | 180.0, 174.8, 169.5, 164.4, 159.4 | 180, 175, 170, 164, 159 |
| 4 | supply | 90.1, 141.0, 169.5, 189.7, 197.1 | 90, 140, 170, 190, 197 |
| 4 | eq price | left 169.5, right 169.5, paper 170 (p.123) | 170 |
| 5 | demand, ranks 1–16 | least-squares line 161.5 − 1.96k | 162 − 2k |
| 5 | supply, ranks 1–16 | least-squares line 94.0 + 1.96k | 94 + 2k |
| 5 | tail demand / supply | 125.1 / 130.6 | 126 / 130 |
| 5 | eq price | left dashed 128.7, right 127.4 | 128 |

The adjustments that are more than rounding, all within the ±1.4 raw error:

- Market 1: connector and tail sit 1.0 to 1.4 below the left-panel reading, to follow the design regularity and the right-panel equilibrium line (81.7). A pure-rounding alternative (87, 83, 78 on demand; 70, 83, 95 on supply) also gives 90.0 exactly. It is recorded as deviation D2.
- Market 3: demand step 1 is 133 where the reading is 134.0. The check needs demand minus supply at step 1 to be 43, not 44. Setting supply step 1 to 91 instead is equally close to the reading. This is deviation D3.
- Market 4: supply step 2 is 140 where the reading is 141.0. Check (b) forces this: 141 gives 48.4%, not 48.8%. This is deviation D5.
- Market 5: the tail gap is 4 (126 and 130) where the reading is 5.5. This is the largest adjustment and rests on the efficiency check (deviation D4). Without a one-unit connector the arithmetic cannot work: 16 + 20 units would need a gap of 3.8.

### 3.4 Checks (script kept outside the repo, exact integer arithmetic)

(a) Equilibrium against pp.123–124. Stated: lowest price 69 in market 2, highest 170 in market 4, lowest volume 6 in market 3, highest 24 in market 1, and a unique equilibrium price in all markets. Equilibrium volume is the count of units with value strictly above cost (A9).

| Market | Units per side | Equilibrium price | Unique | Volume (strict) | Weak volume |
|---|---|---|---|---|---|
| 1 | 36 | 82 | yes | 24 | 30 |
| 2 | 36 | 69 | yes | 24 | 30 |
| 3 | 18 | 95 | yes | 6 | 12 |
| 4 | 30 | 170 | yes | 12 | 18 |
| 5 | 36 | 128 | yes | 16 | 17 |

All stated values reproduce. Markets 2, 4 and 5 volumes are read from Figs 2, 4 and 5 (dashed vertical lines at 24, 12 and 16) and agree.

(b) ZI-U efficiency against Table 2 (p.132). Both sides have equal unit counts, so ZI-U trades every unit and efficiency is total value minus total cost over the maximum surplus (A7).

| Market | Max surplus | ZI-U surplus | Exact ratio | Percent | Table 2 | Match to 0.1 pp |
|---|---|---|---|---|---|---|
| 1 | 1,020 | 918 | 9/10 | 90.00 | 90.0 | yes |
| 2 | 1,020 | 918 | 9/10 | 90.00 | 90.0 | yes |
| 3 | 258 | 198 | 33/43 | 76.74 | 76.7 | yes |
| 4 | 750 | 366 | 61/125 | 48.80 | 48.8 | yes |
| 5 | 544 | 468 | 117/136 | 86.03 | 86.0 | yes |

(c) ZI-U trades per period against Fig 6 (p.130). Fig 6's ZI-U curves run to transaction number 36, 36, 18, 30 and 36 in markets 1–5. The schedules give 36, 36, 18, 30 and 36 units per side. All match. For information only, the ZI-C curves in Fig 6 reach 27, 27, 8, 17 and 19 (reported, not a check).

**Independent check of the splits (not a gate).** A rough ZI-U simulation by the writer (A2 improvement rule, uniform trader choice) gave mean per-period profit RMS differences of 174, 234, 101, 385 and about 212 against Table 3's ZI-U row of 225.48, 253.12, 90.54, 363.80 and 156.28 (period-to-period standard deviation about 50, so a six-period mean has an error of about 20). Rank and step splits gave the same numbers, so Table 3 does not pick a split. Markets 1 and 5 are equally far off: the economist's run gives 174.2 against 225.48 (market 1, 2.9 s.e.) and 214.9 against 156.28 (market 5, 2.8 s.e.). This hints that A2 or A4 differs from the original, or the split does. It is logged as open in section 10 (D6).

**Optional.** The authors could be asked for the original Market-2001 schedules (ticket 34, decision 3). If obtained, they replace section 3 and the change is logged.

## 4. Published results to dock against

### 4.1 Prices (pp.126–130)

- ZI-U prices "exhibit little systematic pattern and no tendency to converge" (p.126).
- ZI-C prices show no learning across periods, are more volatile than human prices and less volatile than ZI-U prices, and converge slowly toward equilibrium within a period (p.129).
- Fig 6 (p.130): RMSD of transaction prices from the equilibrium price against transaction number, averaged over the six periods (p.129).
- Table 1 (p.131), ZI-C regression of RMSD on transaction sequence number: slope β (standard error), R².

| Market | β (s.e.) | R² |
|---|---|---|
| 1 | −.64 (.10) | .60 |
| 2 | −.61 (.08) | .66 |
| 3 | −1.23 (.60) | .41 |
| 4 | −3.59 (.52) | .79 |
| 5 | −.83 (.14) | .65 |

"Markets with ZI-U traders do not converge" and the ZI-U slopes are not significant (p.129).

### 4.2 Efficiency (pp.131–133)

- Definition (p.131): total profit earned by all traders divided by the maximum total profit (consumer plus producer surplus), following Smith (1962).
- Efficiency of ZI-U is constant across periods. "The maximum possible number of units ... is always traded" (p.131). Negative surplus is extracted from extramarginal units (p.132).
- Table 2 (p.132), mean efficiency in %, each a mean over the six periods of one session:

| Traders | M1 | M2 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| ZI-U | 90.0 | 90.0 | 76.7 | 48.8 | 86.0 |
| ZI-C | 99.9 | 99.2 | 99.0 | 98.2 | 97.1 |
| Human | 99.7 | 99.1 | 100.0 | 99.1 | 90.2 |

- ZI-C average 98.7 (p.133). Human average 97.9 over 29 periods (p.133).
- Fig 7 (p.132): periods are independent and identically distributed for ZI traders ("an independently and identically distributed random variable").
- fn 5 (p.131): Spearman rank correlation between the actual and the efficient order of surplus extracted, on average ZI-C .74, ZI-U .42, human .52.
- fn 6 (p.132): the shape of the curves beyond the equilibrium point affects efficiency.

### 4.3 Profit dispersion (pp.133–134)

- fn 9 (p.133): let a_i and π_i be the actual and theoretical equilibrium profits of trader i, i = 1..n. Dispersion is [n⁻¹ Σ_i (a_i − π_i)²]^0.5.
- Fig 8 (p.134) shows it by period; Table 3 (p.134) its average:

| Traders | M1 | M2 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| ZI-U | 225.48 | 253.12 | 90.54 | 363.80 | 156.28 |
| ZI-C | 28.53 | 49.81 | 15.90 | 60.47 | 19.07 |
| Human | 18.67 | 28.74 | 8.23 | 15.37 | 30.69 |

- Text (p.134): dispersion is greatest for ZI-U and lowest for humans. ZI-C is "close to the human markets but has a greater magnitude".

## 5. Ambiguities and how we fill them

"R" means a sensitivity run is part of the protocol (R1 to R4). Page numbers are the source of the gap.

| # | Gap | Interpretation | Sens. |
|---|---|---|---|
| A1 | Schedules exist only as graphs (pp.124–128). Which trader holds which step is not shown. | Digitised in section 3; rank split in markets 1–4, three-and-three split in market 5. ZI-U efficiency does not depend on the split; ZI-C efficiency does (section 3.2). | R1: market 5 at 2-and-4 and 4-and-2; market 1 at the step split. Report ZI-C efficiency and S3 for each split. |
| A2 | Improvement rule. The paper says only that buyers "can subsequently raise the bid" (p.122). | A bid not above the standing bid, or an ask not below the standing ask, is ignored. The trader's turn is used up. | |
| A3 | Out-of-range ZI-C draws: first "ignored", then "the support ... was restricted" (p.123). These differ: wasted turns change how often each side submits. | Restricted support: bids on 1..value of the unit being traded, asks on cost..200. Alternative recorded: draw on 1..200 and ignore invalid orders. | R2: ignore invalid draws |
| A4 | Who submits next. The paper says only that Market-2001 lets human and machine traders operate together (p.121); the machine traders' order of submission is not specified. | Each step picks one trader uniformly (keyed random) among traders with units left. Finished traders leave. | |
| A5 | Period end. 30 seconds cannot be turned into steps (p.122). | Section 7. | R3: caps 100/300/1,000/3,000 |
| A6 | Equilibrium price for RMSD and profits. | Unique integer prices: 82, 69, 95, 170, 128 (section 3). No flat overlap, so no midpoint rule is needed. | R4: market 1 at 83 (D2) |
| A7 | Efficiency. | Realised surplus over maximum surplus (p.131), stored as an exact ratio of integers (section 8). Negative under ZI-U when extramarginal units trade at a loss (p.132). | |
| A8 | Order of a trader's own units. | Buyers trade highest value first, sellers lowest cost first. Source: fn 5, p.131, "higher-value/lower-cost units ... must be traded first". | |
| A9 | Zero-surplus units (value equals cost, the connector steps). The paper does not say whether they count in the equilibrium volume. | Equilibrium volume counts units with value strictly above cost (gives 24 in market 1, as stated, p.124). Maximum surplus is unaffected (they add zero). In ZI-C such a unit can trade only at a price exactly equal to its value or cost. | |
| A10 | What a ZI-C trader's limit is: the value of the unit being traded, or of any unit? | The value or cost of the unit it is currently trading (p.123 "redemption value of the bidder"; units are traded in order, p.122). | |
| A11 | What happens at a crossing. | A new bid at or above the standing ask trades at the ask's price. A new ask at or below the standing bid trades at the bid's price. This is "the earlier of the two" (p.122). A trade clears both standing orders. | |
| A12 | Period structure and Fig 6. Fig 6 averages RMSD across the six periods (p.129). | Each period starts with fresh endowments and no standing orders. RMSD at sequence number n is the root of the mean squared deviation of the n-th trade price across the periods in which an n-th trade occurs. Sequence numbers with fewer than 2 periods are dropped. | |
| A13 | Table 3 and fn 9. Is n 12 (pooled) or per side? Is "theoretical equilibrium profit" computed at the equilibrium price? | n = 12, buyers and sellers pooled. π_i is trader i's profit if it traded every unit with value above (buyer) or cost below (seller) the equilibrium price, at that price. | R1 |
| A14 | Schedules of the machine sessions against fn 3 (p.124). | Machine sessions use the schedules in the top and middle left panels. Human-only differences (extra buyer or seller) are not modelled. | |
| A15 | Digitisation error. | Up to ±1 price unit per plateau (section 3.3). Alternative readings in D2 to D5. | R4 and D2 to D5 in section 10 |

## 6. Mapping to EconLab (SRS 9.2)

| Market profile item (9.2) | Rule |
|---|---|
| Participants | 12 traders, 6 buyers and 6 sellers, identical ZI rules (p.121) |
| Goods | one commodity, units traded one at a time (p.122) |
| Access requirements | ZI-C: budget constraint (bid at most value, ask at least cost). ZI-U: none (p.123) |
| Order submission | one uniform random draw per step, one trader per step (A3, A4) |
| Matching and allocation | standing best bid and best ask; improvement rule (A2); crossing (A11) |
| Price formation | price of the earlier order (p.122). This is not a fixed or adjusting price, so it must be declared as its own stage |
| Settlement | each trade clears one unit and cancels all standing orders (p.122) |
| Unfilled-order disposition | cancelled at every trade and at period end (A5, A12) |

Under SRS 2.2 the manifest declares each of these and the ambiguity choices above.

## 7. Period end (A5)

- **Primary rule:** the period ends when no feasible trade remains.
  - Under ZI-C: no remaining buyer's next value is at least some remaining seller's next cost.
  - Under ZI-U: one side has no units left.
- **Safety cap:** 100,000 submissions per period. The run reports whether the cap was ever hit.
- **Why:** 30 seconds of wall-clock time cannot be translated into steps. The paper chose period length "to allow sufficient time for trading" (p.122), and ZI-U always traded every unit (p.131), so time was not binding.
- **Sensitivity (R3, reported in ticket 36):** caps of 100, 300, 1,000 and 3,000 submissions per period, run for all five markets under ZI-C and ZI-U. A toy run gave ZI-C efficiency 87.8% at a cap of 100 and 98.4% at 1,000. The report shows the ZI-C mean efficiency and the ZI-C RMSD slope per cap and market.
- **Reading the result:** if the primary rule and the 3,000 cap agree to within the S4 margin (±0.5 pp, section 9), the period rule does not matter for the conclusions. If they do not, the report says so.

## 8. Efficiency and profit dispersion in integers

- **Surplus of a unit pair:** value minus cost. Under ZI-U and ZI-C alike, realised surplus is the sum over trades of the buyer's unit value minus the seller's unit cost. The price cancels, so no price enters efficiency.
- **Maximum surplus** M: the sum over rank r of (value_r − cost_r) for ranks with value above cost, buyers and sellers sorted best first (A9).
- **Efficiency:** realised surplus over M, stored as two integers (numerator, denominator). Reports convert to a percentage only at the end, rounded to 0.1 pp. It can be negative (p.132).
- **Profit:** a buyer's profit is the sum of (value − price) over its traded units, a seller's the sum of (price − cost). Profits are integers.
- **Dispersion (fn 9, p.133):** [n⁻¹ Σ_i (a_i − π_i)²]^0.5 with n = 12 (A13). The sum of squares is an exact integer. Only the final division and square root use floats. The per-period value is averaged over periods, as in Table 3.
- **RMSD of prices (Fig 6):** per sequence number, as in A12. For S2(b), RMSD over the last ⌈n/3⌉ trades of a period (n = trades in that period), against the equilibrium price of section 3.

## 9. Pre-registered success criteria

- **S1 (verification):** hand-worked micro-markets match exactly. ZI-C never trades at a loss.
- **S2 (relational equivalence, Axtell et al. 1996):** common random numbers, 1,000 periods per cell, one-sided paired Wilcoxon signed-rank test, α = 0.01/5 within each relation. In every market:
  - (a) ZI-C efficiency beats ZI-U (Table 2);
  - (b) ZI-C trade prices deviate less from the equilibrium price, measured as RMSD over the last ⌈n/3⌉ trades of a period, n = trades in that period (Figs 1–6);
  - (c) ZI-C profit dispersion is below ZI-U's, using fn 9's measure (Table 3).

  Reported but not a gate: the ZI-C RMSD regression slope is negative in each market (Table 1).
- **S3 (against the paper):** for each market, the published ZI-C mean in Table 2 lies inside EconLab's 99.9% predictive interval (Bonferroni over 5 cells) for a mean of n = 6 periods, from 10,000 resamples. Reported, not a CI gate. The ZI-U row is the A1 transcription check, not part of S3.
- **S4 (distributional equivalence):** compare against an independent TypeScript implementation that `qa` writes clean-room from the protocol alone. TOST on mean efficiency per cell, margin ±0.5 percentage points, α = 0.05, N = 2,000 periods. A two-sample KS test at α = 0.01 is a diagnostic only. Every mismatch is explained, never tuned away.

Corrections: Bonferroni over the five markets in S2 (α = 0.01/5 within each relation), over the five cells in S3 (99.9% interval), and none in S4, where each of the five cells is tested at α = 0.05 and reported individually. No test is added after seeing results.

## 10. Deviations log

Entries are dated, with a reason. Any later change to this protocol is added here.

| # | Date | Deviation | Reason | Effect |
|---|---|---|---|---|
| D1 | 2026-12-20 | Schedules are digitised from low-resolution figures and are good to about ±1 price unit per plateau. | The paper gives no table (p.123 and Figs 1–5). | ZI-U efficiency (check b) matches Table 2 to 0.1 pp in all five markets (by construction in markets 3–5, section 3.1). The ZI-C means and the Table 3 values depend on the individual integers. |
| D2 | 2026-12-20 | Market 1: connector and tail steps follow the design regularity and the right-panel equilibrium line (82), not the left-panel reading (83.4, 78.0, 95.0). | Right-panel equilibrium line read 81.7 twice; the left panel is off by 1.7 only in market 1. | Alternative set (87, 83, 78 / 70, 83, 95) gives the same efficiency. Sensitivity R4. |
| D3 | 2026-12-20 | Market 3: demand step 1 is 133 (reading 134.0). | Table 2's 76.7 needs demand minus supply at step 1 to be 43, not 44. | Supply step 1 = 91 is an equal alternative. |
| D4 | 2026-12-20 | Market 5: the tail is 126 and 130 (reading 125.1 and 130.6), 19 units each side after a one-unit connector. | Table 2's 86.0 and Fig 6's 36 ZI-U trades together need a tail loss of 76 over 19 units. | Largest adjustment. Market 5 is the cell to watch in S3 (section 9). |
| D5 | 2026-12-20 | Market 4: supply step 2 is 140 (reading 141.0). | Table 2's 48.8 needs it; 141 gives 48.4. | Forced by check (b). |
| D6 | 2026-12-20 | ZI-U profit-dispersion simulations do not reproduce Table 3's ZI-U row: market 1 174.2 against 225.48 and market 5 214.9 against 156.28 (economist, about 2.8 s.e. each). | Original arrival process, improvement rule and split are unknown (A1, A2, A4). | Not a gate. If S2(c) and S3 hold anyway, it stays an open note. |

No residual remains in check (b) or (c); in markets 3–5 check (b) holds by construction (section 3.1). The residuals in section 3.3 are digitisation choices, listed in D1 to D5.
