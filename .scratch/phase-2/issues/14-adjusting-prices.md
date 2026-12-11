# 14: Prices and wages that adjust

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 13
**SRS:** 3.2, 5.3, 9.1, 9.2, 9.3, 15.3, 16.1, 16.4, 16.5, 17.2, FR-29, AC-03, AC-04, AC-05, AC-08, AC-10, AC-13, AC-17
**ADRs:** 0002, 0003, 0004, 0005, 0006
**Test seam:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

Prices and wages rise in a shortage and fall in a surplus, without anyone editing the manifest.

## Why now

It is the second mechanism of Phase 2 (SRS 22). With fixed prices, the new money of ticket 13 has no effect on prices.

## The idea

A new module, `adjusting_prices`, is a third choice beside `posted_prices` and `administrative_allocation`. It runs the same two markets a day as `posted_prices`, with two differences:

| | `posted_prices` | `adjusting_prices` |
|---|---|---|
| Who sets the price | the manifest, one for everyone | each seller has its own |
| Over time | never changes | after each market, each seller moves its own |

In the labour market the households are the sellers, so each household has its own wage.

## Scope

### 1. The market

A seller's price is a property: `wage` on each household, `price` on each producer. The manifest sets their starting values.

Buyers buy from the cheapest sellers first:

1. Take the sellers who have something to offer, and group them by price.
2. From the cheapest group to the dearest, apply ticket 11's market rule to the group. A buyer's demand is what it still wants, up to what it can still afford at that price.

So with one price, the result is exactly ticket 11's.

Each market takes one stream, `tick.random("rationing")`. Each group where one side is rationed makes one draw from it, as in ticket 11, in group order. All groups trade in one transaction, with the event kinds of ticket 11, `hire` and `sell`.

Example, for any draw. Shop A sells at 2, shop B at 3, and each has 4 loaves.

| | Wants | Money | Buys at 2 | Buys at 3 | Money left |
|---|---|---|---|---|---|
| Household 1 | 3 | 20 | 2 | 1 | 13 |
| Household 2 | 3 | 6 | 2 | 0 | 2 |

A takes 8 and sells out. B takes 3 and has 3 loaves left.

### 2. Changing prices

Right after each market, each active seller moves its own price for the next day:

| The seller | Its price |
|---|---|
| sold everything it offered | rises by one step |
| kept some of it | falls by one step, but never below 1 |
| had nothing to offer | stays |

Selling out counts even if no buyer was left wanting. A market with no trade still lowers prices.

One step is a percentage of the price, rounded down, but at least 1. A percentage of 0 means prices never change.

| Price | Percentage | Rises to | Falls to |
|---|---|---|---|
| 150 | 5 | 157 | 143 |
| 3 | 10 | 4 | 2 |
| 1 | 5 | 2 | 1 |
| 3 | 100 | 6 | 1 |
| 150 | 0 | 150 | 150 |

All the changes of one market are one transaction of their own, with event kind `reprice` and no source. If no price changes, there is no event.

### 3. The module `adjusting_prices`

Version 1, category Allocation. It provides `allocation` version 1, requires `household_demand` version 2 and `money` version 1, and conflicts with `posted_prices` and `administrative_allocation`.

| Parameter | Form |
|---|---|
| `household`, `producer`, `labour`, `good`, `money` | as in `posted_prices` |
| `wage_change`, `price_change` | whole numbers from 0 to 100, with no default: the percentage of one step |

| Phase | Process |
|---|---|
| `planning` | `adjusting_prices/labour` |
| `allocation` | `adjusting_prices/goods` |

**Installing.** It refuses whatever `posted_prices` would. It also refuses, saying why, if:

- the household type lacks `wage`, or the producer type lacks `price`, as a required, mutable whole number with a minimum of exactly 1 and no maximum;
- `money` is `wage` or `price`.

### 4. The guide

`docs/creating-worlds.md` gains a section on `adjusting_prices`, with an example run by `cargo test`. It advises counting money in small units, such as cents, since a price of 2 can only move by half. The mentions of other allocation modules and *What isn't possible yet* are brought up to date.

## What the village shows

Each row is `money_village()` with `adjusting_prices` in place of `posted_prices`, changes of 5, and the bakery starting with 6000. Day 1 has all four combinations:

| Each eats | Starting wage | Starting price | Hours hired of 80 | Loaves sold of those baked | Wage after | Price after | Bakery after | Each household after |
|---|---|---|---|---|---|---|---|---|
| 5 | 75 | 150 | 80 | 40 of 40 | 78 | 157 | 6000 | 0 |
| 3 | 75 | 150 | 80 | 30 of 40 | 78 | 143 | 4500 | 150 |
| 5 | 100 | 200 | 60 | 30 of 30 | 95 | 210 | 6000 | 0 |
| 2 | 100 | 200 | 60 | 20 of 30 | 95 | 190 | 4000 | 200 |

Over a year:

| Village | Result |
|---|---|
| Row 1, and 60 new money a day for the bakery (ticket 13) | the average price and wage over the last 30 days are each more than double those of row 1 alone |
| Row 2, where people want less than they can make | the price and every wage end below 10 |

Each result was tried first in a throwaway model, with at least 40 seeds.

## Interface

`catalogue()` also returns `adjusting_prices`. Nothing else public changes.

## Design limits

- `econlab-kernel`, `econlab-model`, `village()`, `money_village()` and the other modules' behaviour do not change, including `posted_prices`' random draws. One exception: when demand passes the `i64` limit and nobody sells, a `posted_prices` day now completes. If one must, stop and ask the user. Sharing `posted_prices`' code is fine.
- The module keeps its state in the world (ADR 0005), so saves need no change.
- In each market, each entity's money is set at most once, and each price at most once.
- A market's cost is at most the number of buyers times the number of different prices, plus `n log n` in the number of entities. It stops early once nobody can buy more.

## Out of scope

Producers choosing how much to hire or make; prices that account for costs; buyers who know only some prices; bargaining and contracts; price controls; different steps for rising and falling; several goods; businesses opening or closing.

## Known limits

- **A village can stop for good.** A producer still spends all it can on labour, whatever it earns. If wages outrun sales, its money can reach 0, and then nobody is hired again. In the throwaway model, many villages did so within a few years, some within one. It is an outcome, not an error (SRS 16.4). New businesses (ticket 16) are the planned remedy.
- Where people want less than they can make, prices and wages fall towards 1.
- Households know every price (SRS 7.3 comes later).
- The percentage applies once per market. Markets run daily, as in `posted_prices`.
- A rise followed by a fall does not return to exactly the same price.

## Acceptance criteria

- [ ] Scope 1's example gives the result shown. Where a group is rationed, each draw gives the shares of ticket 11's rule, including when two groups in one market are.
- [ ] With both changes at 0 and `money_village()`'s wage and price, every day of 365 ends with the same money, stocks and `unmet` as `posted_prices`.
- [ ] Every row of Scope 2's two tables holds, in both markets.
- [ ] Two sellers of one type can end a day with different prices, and the next day the cheaper one sells first.
- [ ] Both tables in *What the village shows* hold, the second for seeds 1 to 5.
- [ ] Each market's goods and money change hands in one transaction, and its price changes in one `reprice` event after it. A market where no price changes has no such event.
- [ ] Nobody gets more than it wants or can afford, sells more than it holds, or goes below 0 money. Every price stays at 1 or more. The total of money changes only as `fixed_money` or `issued_money` allows.
- [ ] Inactive entities take no part and keep their prices. With no producers, households, labour, goods or money, the day still completes.
- [ ] Amounts and prices near the `i64` limit work, and passing it stops the simulation with an error, not a panic.
- [ ] Each reason to refuse in Scope 3 returns `ManifestError::Install` with a message naming the cause. A change below 0 or above 100 returns `InvalidParameter`. Listing it before what it requires returns `MissingInterface`, and listing it with either module it conflicts with returns `Conflict`.
- [ ] A run saved and loaded after day 10 matches an uninterrupted one on each day to 30, events included.
- [ ] Two runs with the same seed are identical, and another seed differs in a shortage.
- [ ] `econlab-kernel` and `econlab-model` are unchanged, and all of tickets 02 to 13's behaviours still hold.
- [ ] The guide's new example runs in `cargo test`.
- [ ] `npm run check` passes.

## Progress

- Buyers buy from the cheapest sellers first (Scope 1).
- Each seller moves its own price after each market, in one `reprice` event (Scope 2).
- `adjusting_prices` refuses what it cannot use (Scope 3).
- The village results, rationing draws, limits, inactivity and saving are tested.
- The guide covers `adjusting_prices` (Scope 4).
- `wage` and `price` must have a minimum of exactly 1 (found in review; the user chose this).
