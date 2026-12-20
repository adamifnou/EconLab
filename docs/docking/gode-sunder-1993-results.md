# Gode and Sunder (1993) docking: results

Ticket 36. Protocol: `docs/docking/gode-sunder-1993.md` (pre-registered). Every number here comes from `docs/docking/gode-sunder-1993/results.json` (generated at commit `acc4418`) and from `node tools/docking/gode-sunder/compare.ts`. Nothing was tuned after seeing results.

## 1. Summary

| Criterion | Result |
|---|---|
| S1 verification | pass (tests run by `npm run check`) |
| S2 relational equivalence | pass: (a), (b) and (c) pass in all five markets |
| S3 against the paper (reported per market) | markets 1, 3, 5 pass; markets 2, 4 fail |
| S4 distributional equivalence | pass in all five markets (TOST); KS is a diagnostic only |
| ZI-U transcription check (Table 2) | matches in all five markets; by construction in markets 3 to 5 (protocol 3.1), so independent evidence only in markets 1 and 2 |
| 100,000 safety cap | never hit: 0 cap events in the ten primary runs |

## 2. S1: verification

- Rust: the `double_auction` tests in `crates/mechanisms/tests/double_auction.rs`, including that `zi_constrained` and `zi_constrained_ignore` never trade at a loss, and that an invalid `zi_constrained_ignore` order uses up the turn (so a small cap is hit more often). The event-record tests are in `crates/experiment/tests/run.rs`. `npm run check` runs them through `cargo test`.
- Reference: the clean-room reference's own tests (`tools/docking/gode-sunder/reference.test.ts`), plus the tests of the statistics, metrics, gates and comparison code. `npm run check` runs them through `npm run test:docking`.
- The reference was written by a fresh `qa` agent that was given only the protocol, the ticket's Decisions section, `package.json` and `vite.config.ts`, and told not to open the Rust code (see the ticket's Progress).
- `npm run check` also reruns the engine and checks that the reference's schedules equal the manifests' and that the engine's output matches the committed fingerprint.

## 3. S2: relational equivalence

One-sided paired Wilcoxon test, 1,000 periods per cell, common random numbers (one seed), pass at p < 0.002 (0.01 over five markets). Efficiency (a) is tested on realised surplus as integers; the maximum surplus is the same in both rules, so the ranks are the same as efficiency's.

| Market | (a) efficiency p | (b) RMSD p | (c) dispersion p | Result |
|---|---|---|---|---|
| 1 | < 1e-15 | < 1e-15 | < 1e-15 | pass |
| 2 | < 1e-15 | < 1e-15 | < 1e-15 | pass |
| 3 | < 1e-15 | < 1e-15 | < 1e-15 | pass |
| 4 | < 1e-15 | < 1e-15 | < 1e-15 | pass |
| 5 | < 1e-15 | < 1e-15 | < 1e-15 | pass |

## 4. S3: against the paper

Table 2's ZI-C value against the engine's 99.9% predictive interval for a mean of 6 periods (10,000 resamples of the 2,000 ZI-C periods). Reported, not a gate.

| Market | ZI-C mean (%) | 99.9% interval | Table 2 ZI-C | Inside? |
|---|---|---|---|---|
| 1 | 99.86 | 99.48 to 100.00 | 99.9 | pass |
| 2 | 99.78 | 99.35 to 100.00 | 99.2 | fail |
| 3 | 99.61 | 98.39 to 100.00 | 99 | pass |
| 4 | 99.48 | 98.33 to 100.00 | 98.2 | fail |
| 5 | 97.39 | 96.02 to 98.59 | 97.1 | pass |

Markets 2 and 4 fail. In market 2 the interval is 99.35 to 100.00 and the published value is 99.2. In market 4 the interval is 98.33 to 100.00 and the published value is 98.2. In both, the published value lies just below the interval, so the engine's ZI-C efficiency is higher than the paper's. The protocol states that the digitised schedules are good to about one price unit and that ZI-C results depend on the individual integers (D1). This document does not test that as the cause. The failures are reported as found and no input was adjusted.

## 5. S4: distributional equivalence

TOST on mean ZI-C efficiency, engine against the reference, 2,000 periods each, margin ±0.5 pp, alpha 0.05. The KS test is a diagnostic only.

| Market | Engine mean (%) | Reference mean (%) | Difference (pp) | TOST p | Result | KS d | KS p |
|---|---|---|---|---|---|---|---|
| 1 | 99.860 | 99.857 | 0.003 | < 1e-15 | pass | 0.0065 | 1 |
| 2 | 99.784 | 99.758 | 0.026 | < 1e-15 | pass | 0.0445 | 0.0381 |
| 3 | 99.607 | 99.621 | -0.015 | < 1e-15 | pass | 0.0095 | 1 |
| 4 | 99.478 | 99.459 | 0.019 | < 1e-15 | pass | 0.0170 | 0.935 |
| 5 | 97.389 | 97.320 | 0.069 | < 1e-15 | pass | 0.0375 | 0.12 |

The engine and the reference use different random generators, so their draws differ; the means agree within the margin in every market. The KS p-values for markets 2 and 5 are the lowest (0.038 and 0.120).

## 6. Against the paper

**Table 2, mean efficiency (%).** ZI-U matches to 0.1 pp in all five markets. In markets 3 to 5 this holds by construction (protocol 3.1), so only markets 1 and 2 are independent evidence. ZI-C is compared in section 4.

| Market | ZI-U engine | ZI-U Table 2 | ZI-C engine | ZI-C Table 2 |
|---|---|---|---|---|
| 1 | 90.0 | 90.0 | 99.9 | 99.9 |
| 2 | 90.0 | 90.0 | 99.8 | 99.2 |
| 3 | 76.7 | 76.7 | 99.6 | 99 |
| 4 | 48.8 | 48.8 | 99.5 | 98.2 |
| 5 | 86.0 | 86.0 | 97.4 | 97.1 |

**Table 1, ZI-C slope of RMSD on sequence number.** The slope is fitted over 2,000 periods, not 6 as in the paper, so the R² values are not comparable and the standard errors are much smaller. Reported, not a gate.

| Market | Slope | s.e. | R² | Table 1 slope |
|---|---|---|---|---|
| 1 | -0.73 | 0.008 | 1.00 | -0.64 |
| 2 | -0.92 | 0.014 | 0.99 | -0.61 |
| 3 | -2.00 | 0.168 | 0.93 | -1.23 |
| 4 | -3.35 | 0.114 | 0.98 | -3.59 |
| 5 | -0.62 | 0.021 | 0.97 | -0.83 |

**Table 3, mean profit dispersion** (fn 9, n = 12).

| Market | ZI-C engine | ZI-C Table 3 | ZI-U engine | ZI-U Table 3 |
|---|---|---|---|---|
| 1 | 32.77 | 28.53 | 172.47 | 225.48 |
| 2 | 50.38 | 49.81 | 232.17 | 253.12 |
| 3 | 17.30 | 15.9 | 99.41 | 90.54 |
| 4 | 64.33 | 60.47 | 384.93 | 363.8 |
| 5 | 19.63 | 19.07 | 215.43 | 156.28 |

**Trades per period against Fig 6.** Fig 6's counts are read from the figure.

| Market | ZI-C trades per period | Fig 6 ZI-C | ZI-U trades per period | Fig 6 ZI-U |
|---|---|---|---|---|
| 1 | 30.00 | 27 | 36 | 36 |
| 2 | 30.00 | 27 | 36 | 36 |
| 3 | 12.00 | 8 | 18 | 18 |
| 4 | 18.00 | 17 | 30 | 30 |
| 5 | 20.27 | 19 | 36 | 36 |

ZI-C trades more units per period than Fig 6 shows in every market. Under ZI-C the period runs until the zero-surplus connector units have traded, and they can only trade at exactly the equilibrium price (economist note 1; protocol 7 and A9). This suggests that the paper's 30 seconds cut only zero-surplus trades. That is not tested here.

**RMSD over the last third of trades, with and without zero-surplus trades** (mean over periods; equilibrium prices 82, 69, 95, 170, 128).

| Market | ZI-C with | ZI-C without | ZI-U with | ZI-U without |
|---|---|---|---|---|
| 1 | 4.15 | 6.36 | 60.26 | 60.34 |
| 2 | 4.88 | 7.53 | 65.12 | 65.21 |
| 3 | 0.28 | 6.86 | 57.54 | 57.26 |
| 4 | 1.67 | 12.06 | 89.23 | 89.21 |
| 5 | 4.17 | 4.52 | 63.48 | 63.57 |

The connector trades happen at the equilibrium price, so they pull the RMSD toward 0: in market 3 it is 0.28 with them and 6.86 without. They plausibly also steepen the Table 1 slopes (market 3: -2.00 against the published -1.23). The slopes were not refitted without these trades.

## 7. Sensitivity

**R1 and R4: splits and the price-83 set.** ZI-C, 1,000 periods and seed 1 for the variants, 2,000 periods for the primary rows. RMSD is the mean over the last third of trades, with and without zero-surplus trades, at each run's own equilibrium price.

| Run | ZI-C efficiency (%) | 99.9% interval | Published | S3 | Trades per period | RMSD with | RMSD without | Dispersion |
|---|---|---|---|---|---|---|---|---|
| Market 1, primary (2,000 periods, price 82) | 99.86 | 99.48 to 100.00 | 99.9 | pass | 30.00 | 4.15 | 6.36 | 32.77 |
| R1 market 1, step split (price 82) | 98.93 | 97.50 to 99.84 | 99.9 | fail | 30.15 | 6.85 | 8.22 | 33.07 |
| R4 market 1, D2 set (price 83) | 99.84 | 99.40 to 100.00 | 99.9 | pass | 30.00 | 4.23 | 6.49 | 35.22 |
| Market 5, primary 3-and-3 (2,000 periods, price 128) | 97.39 | 96.02 to 98.59 | 97.1 | pass | 20.27 | 4.17 | 4.52 | 19.63 |
| R1 market 5, 2-and-4 (price 128) | 96.07 | 94.49 to 97.61 | 97.1 | pass | 22.02 | 3.81 | 4.13 | 21.57 |
| R1 market 5, 4-and-2 (price 128) | 98.27 | 97.24 to 99.33 | 97.1 | fail | 19.09 | 4.66 | 4.97 | 19.36 |

**R2: ignore invalid ZI-C orders.** Draws over 1..200, invalid orders ignored (protocol A3).

| Market | ZI-C primary rule (2,000 periods) | R2 ZI-C ignore (1,000 periods) |
|---|---|---|
| 1 | 99.86 | 99.85 |
| 2 | 99.78 | 99.85 |
| 3 | 99.61 | 99.60 |
| 4 | 99.48 | 99.67 |
| 5 | 97.39 | 97.71 |

**R3: period length.** Caps on submissions per period, 1,000 periods, seed 1. Slope is the ZI-C RMSD slope as in Table 1.

| Market | Cap | ZI-C eff (%) | ZI-C slope | ZI-C capped (of 1,000) | ZI-U eff (%) | ZI-U capped (of 1,000) |
|---|---|---|---|---|---|---|
| 1 | 100 | 58.11 | -0.91 | 1000 | 89.07 | 1000 |
| 1 | 300 | 92.56 | -0.67 | 1000 | 90.00 | 0 |
| 1 | 1000 | 99.81 | -0.70 | 997 | 90.00 | 0 |
| 1 | 3000 | 99.86 | -0.73 | 674 | 90.00 | 0 |
| 2 | 100 | 58.59 | -0.77 | 1000 | 89.02 | 1000 |
| 2 | 300 | 92.96 | -0.84 | 1000 | 90.00 | 0 |
| 2 | 1000 | 99.63 | -0.89 | 993 | 90.00 | 0 |
| 2 | 3000 | 99.78 | -0.92 | 595 | 90.00 | 0 |
| 3 | 100 | 83.13 | -1.28 | 1000 | 76.76 | 4 |
| 3 | 300 | 97.98 | -2.26 | 1000 | 76.74 | 0 |
| 3 | 1000 | 99.53 | -2.05 | 999 | 76.74 | 0 |
| 3 | 3000 | 99.59 | -2.18 | 682 | 76.74 | 0 |
| 4 | 100 | 86.06 | -2.82 | 1000 | 67.60 | 977 |
| 4 | 300 | 98.32 | -3.44 | 1000 | 48.80 | 0 |
| 4 | 1000 | 99.34 | -3.30 | 983 | 48.80 | 0 |
| 4 | 3000 | 99.48 | -3.33 | 544 | 48.80 | 0 |
| 5 | 100 | 47.31 | -0.74 | 1000 | 77.36 | 1000 |
| 5 | 300 | 84.74 | -0.63 | 1000 | 86.03 | 0 |
| 5 | 1000 | 97.14 | -0.60 | 653 | 86.03 | 0 |
| 5 | 3000 | 97.37 | -0.62 | 59 | 86.03 | 0 |

**Reading the result (protocol 7).** Primary rule (run to the end, 2,000 periods) against the 3,000 cap (1,000 periods), mean efficiency, against ±0.5 pp.

| Market | ZI-C primary | ZI-C cap 3,000 | Diff (pp) | Within ±0.5? | ZI-U primary | ZI-U cap 3,000 | Diff (pp) | Within ±0.5? |
|---|---|---|---|---|---|---|---|---|
| 1 | 99.86 | 99.86 | +0.00 | yes | 90.00 | 90.00 | +0.00 | yes |
| 2 | 99.78 | 99.78 | -0.01 | yes | 90.00 | 90.00 | +0.00 | yes |
| 3 | 99.61 | 99.59 | -0.01 | yes | 76.74 | 76.74 | +0.00 | yes |
| 4 | 99.48 | 99.48 | +0.00 | yes | 48.80 | 48.80 | +0.00 | yes |
| 5 | 97.39 | 97.37 | -0.02 | yes | 86.03 | 86.03 | +0.00 | yes |

**Why many periods hit the cap.** The economist's check of the capped periods found that in every capped period at the 3,000 cap, the only trades left were zero-surplus connector units. These trade only at exactly the equilibrium price and add nothing to efficiency, which is why efficiency barely moves at 3,000. At the 1,000 cap, 92 of market 1's 997 capped periods still had a positive-surplus trade left. At 300 and 100 the cap cuts positive-surplus trades and efficiency falls (market 1: 92.56 and 58.11). The 100,000 safety cap was never hit in the ten primary runs.

**R4: equilibrium price 83 (D2).** Market 1 with the D2 set is in the table above, next to the primary market 1 at 82.

## 8. Deviations (2026-12-20)

D1 to D6 are carried from the protocol, section 10:

- D1: schedules are digitised and good to about ±1 price unit per plateau.
- D2: market 1 connector and tail steps follow the right-panel equilibrium line (82); the alternative set gives price 83 (R4).
- D3: market 3 demand step 1 is 133.
- D4: market 5 tail is 126 and 130, 19 units each side after a one-unit connector.
- D5: market 4 supply step 2 is 140.
- D6: ZI-U profit dispersion does not reproduce Table 3's ZI-U row in markets 1 and 5 (see section 6).

New in this ticket:

- D7: Table 1 slopes are fitted on all 2,000 ZI-C periods, not 6.
- D8: S4's reference uses its own generator (xoshiro128**) and its own seed (the market number), so the engine and the reference do not share random draws.
- D9: S3 uses one seed and 2,000 periods as the sample for the resampling, and n = 6 for the predictive mean.
- D10: sensitivity runs (R1 to R4) use 1,000 periods and one seed.
- D11: buyers' money is sized at 200 × units × 3,000 so no run stops for lack of money (economist note 3). Money is not re-endowed each period.

Implementation note: the engine's event records omit changes of zero, so a zero-surplus trade has no surplus change in its record. The comparison reads a missing change as 0.

## 9. Reproduction

- `npm run check` runs everything. The comparison alone: `node tools/docking/gode-sunder/compare.ts` (add `--report` to rewrite `results.json`, `--update-fingerprint` to rewrite the fingerprint).
- Commit: `acc4418` (`results.json` was generated there).
- Apple Silicon: native aarch64-macos, engine 0.1.0, SipHash-2-4. Fingerprint `1aa14d2be67497d3`.
- Linux x86_64 (GitHub Actions ubuntu-24.04, runs 50662422560 at commit abda8d6 and 50664469645 at commit 684dac2, the latter after the last engine change): fingerprint 1aa14d2be67497d3 both times, identical to Apple Silicon; `npm run check` passed.
- Scope: the fingerprint covers the five primary runs (S2, S4 and the transcription check). The sensitivity and variant runs are not fingerprinted.

## 10. ODD description

Generated by `describe_model` (`crates/model/src/describe.rs`) for `docs/docking/gode-sunder-1993/market-1.json` with the mechanisms catalogue, using a throwaway program that was deleted afterwards. The text is verbatim.

````markdown
# gode sunder market 1 v1

Engine 0.1.0.

## 1. Purpose and patterns

Not stated in the manifest.

Deliberately not modelled: Behavior, Information, Demographics, Production, Ownership, Institutions, ExternalSector.

## 2. Entities, state variables and scales

### buyer (version 1)

- money: Integer, unit none, changes
- limits: String, unit none, fixed
- surplus: Integer, unit none, changes

### seller (version 1)

- money: Integer, unit none, changes
- limits: String, unit none, fixed
- surplus: Integer, unit none, changes

### Resources

- units: unit unit, Consumable, storable, transferable


## 3. Process overview and scheduling

One tick is one day.

Each tick runs the phases in this order, and the processes of a phase in the order listed.

### demographics


### policy


### information


### planning


### production


### allocation

- double_auction/period

### settlement


### insolvency



## 4. Design concepts

- Background: fixed_money: Conservation of money in exchange with no debt, as in Dragulescu & Yakovenko 2000, Statistical mechanics of money (Eur. Phys. J. B 17); the implementation is EconLab's own. double_auction: Gode & Sunder 1993, Allocative efficiency of markets with zero-intelligence traders, Journal of Political Economy 101(1); gaps filled in docs/docking/gode-sunder-1993.md.
- Decision-making: not modelled
- Learning: not modelled
- Sensing: fixed_money: The money property of every entity, checked after each transaction. double_auction: Each trader uses only its own next limit; it observes nothing and does not learn. The market ignores orders that do not improve the standing bid or ask.
- Prediction: not modelled
- Interaction: double_auction: Buyers and sellers trade through standing bids and asks.
- Collectives: not modelled
- Heterogeneity: double_auction: Each trader has its own list of limits.
- Stochasticity: double_auction: Who submits and at what price are random draws.
- Observation: double_auction: Each trader's realised surplus is a property, and each trade an event. the engine records every event and a summary of the world at each tick (SRS 16.5).

## 5. Initialization

Seed: 1.

### 6 buyer

- money = 3600000
- limits = 102 97 92 87 82 77

### 6 seller

- money = 0
- limits = 34 46 58 70 82 94


## 6. Input data

None beyond the manifest.

## 7. Submodels

### fixed_money v1

- property = money

**Inputs.** The named money property on every type that holds it.

**Outputs.** No change to money; it adds a guard and a check on the supply.

**Constraints.** No transaction may create or destroy money, create a debt, or end an entity that holds money; rules may read money but not change it.

**Information.** The money property of every entity, checked after each transaction.

**Randomness.** It uses no random streams.

**Failure.** Refuses to install if no type has the property, it is not a required mutable whole number (a declared minimum must be exactly 0), or the total exceeds the largest whole number. A transaction that changes the supply or makes a debt is refused, which stops the run with an error.

**Rule.** The money supply is fixed: money moves between holders but its total never changes, and no holder may go below zero.

**Source.** Conservation of money in exchange with no debt, as in Dragulescu & Yakovenko 2000, Statistical mechanics of money (Eur. Phys. J. B 17); the implementation is EconLab's own.

### double_auction v1

- buyer = buyer
- seller = seller
- units = units
- money = money
- limits = limits
- surplus = surplus
- rule = zi_constrained
- lowest = 1
- highest = 200
- cap = 100000

**Inputs.** Each trader's limits text (whole numbers separated by spaces, in trading order: a buyer's values, a seller's costs) and its money; the units resource; the rule and the price bounds.

**Outputs.** Units moving from sellers to buyers and money the other way, one `trade` event per unit; each trader's realised surplus for the period; `open` and `close` (or `cap`) events that deal and remove units.

**Constraints.** Units and money are conserved by every trade. Every order lies within the rule's range. Under zi_constrained and zi_constrained_ignore no trade is at a loss. A trader trades its units in the order of its limits. Under zi_constrained and zi_constrained_ignore every limit lies within the price bounds.

**Information.** Each trader uses only its own next limit; it observes nothing and does not learn. The market ignores orders that do not improve the standing bid or ask.

**Randomness.** Uses two streams: `arrival` draws which trader with units left submits next, and `orders` draws the order's price.

**Failure.** Refuses to install if the types are the same or lack a property, the units are not transferable, the limits are not valid whole numbers (or, under zi_constrained and zi_constrained_ignore, not within the price bounds), lowest is above highest, or the cap is below 1. Stops the run with an error if a buyer cannot pay or an amount overflows. The `cap` event reports a period ended by the cap.

**Rule.** Each tick is one period. Sellers get one unit per cost. A random trader with units left submits a random order: under zi_constrained a buyer bids from the lowest bound to its value and a seller asks from its cost to the highest bound, under zi_constrained_ignore and zi_unconstrained both draw over the whole range, but under zi_constrained_ignore a bid above the unit's value or an ask below its cost is ignored. An order that does not improve the standing bid or ask is ignored; one that crosses trades at the standing order's price, and both standing orders are cleared. The period ends when no feasible trade remains or at the cap, and leftover units are removed.

**Source.** Gode & Sunder 1993, Allocative efficiency of markets with zero-intelligence traders, Journal of Political Economy 101(1); gaps filled in docs/docking/gode-sunder-1993.md.
````
