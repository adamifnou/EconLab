# 09: Fairer sharing in a shortage

**Status:** resolved
**Level:** Critical
**Blocked by:** 08
**SRS:** 7.2, 7.4, 9.1, 9.5, 17.2, FR-09, FR-11, AC-01, AC-02, AC-05, AC-08, AC-13
**ADRs:** 0002, 0003, 0004, 0005
**Test seam:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

When there is too little bread, a household with a small claim gets its fair share over time, and nobody's savings come before another household's meal.

## Why now

Ticket 08's economics review left three notes. This ticket settles two of them, before a second allocation module (posted prices) relies on the same household properties.

| Note | Decision |
|---|---|
| A small claim can get nothing every day | Fixed: Scope 1 |
| In a shortage, saving counts as much as eating | Fixed: Scope 2 |
| Labour is spread without regard to batch size | Waits until producers have a capacity. Until then, the best answer is always to send all labour to one producer, which makes having several pointless. |

## Scope

### 1. Rounding by chance, in proportion

Today, leftover loaves always go to the largest remainders, so the same households win every day. Instead, each household's chance of the extra loaf equals its remainder. An exact share of 0.3 loaves becomes 1 loaf on about 30% of days.

To share `A` units among claims that add up to `T`, where `A < T`:

- Draw one whole number `u = tick.random("rounding").between(0, T - 1)`.
- Take households in identifier order. Let `C` be `A` times the sum of the claims up to and including this household, and `B` the same without it.
- The household gets `floor((C + u) / T) - floor((B + u) / T)`.

This hands out exactly `A`. Everyone gets their exact share rounded up or down, and so never more than they claimed. It replaces the largest remainders and the `"ties"` stream.

Example: 7 loaves for claims of 5, 3 and 2. The exact shares are 3.5, 2.1 and 1.4.

| `u` | Shares |
|---|---|
| 0 to 3 | 3, 2, 2 |
| 4 | 3, 3, 1 |
| 5 to 9 | 4, 2, 1 |

Example: 3 loaves for claims of 3, 3, 3 and 1. Under ticket 08's rule the last household never ate.

| `u` | Shares |
|---|---|
| 0 | 0, 1, 1, 1 |
| 1 | 1, 0, 1, 1 |
| 2 | 1, 1, 0, 1 |
| 3 to 9 | 1, 1, 1, 0 |

One draw serves every household, so on a given day their results are linked, and adding a household can change the others' luck. Both are accepted: the long-run shares are right, and it needs no memory of earlier days.

### 2. Today's meals before savings

A new household property, declared by the manifest like `wanted` (a required whole number, minimum 0 or more):

| Property | Set by | Meaning |
|---|---|---|
| `urgent` | behavior | how much of `wanted` is for today; never more than `wanted` |

- **`subsistence`** sets `urgent` in its `work` process, to `need - held`, or 0 if that is negative. `wanted` is unchanged.
- **`administrative_allocation`** shares the good in two rounds. Let `A` be all that producers hold, `W` the sum of `wanted` and `U` the sum of `urgent`.

| Case | Each household gets |
|---|---|
| `A >= W` | its `wanted` |
| `U <= A < W` | its `urgent`, plus its share of `A - U` by Scope 1, where its claim is `wanted - urgent` |
| `A < U` | its share of `A` by Scope 1, where its claim is `urgent` |

At most one draw is made a day. It is still one transaction, with producers emptied in identifier order. A household whose `urgent` is above its `wanted` is a process error.

Example: needs of 1 and 5, nothing held and a `reserve` of 10, so `urgent` is 1 and 5, and `wanted` is 11 and 15.

| Loaves | Shares | Why |
|---|---|---|
| 6 | 1 and 5 | exactly everyone's meal; ticket 08 gave 3 and 3 |
| 10 | 3 and 7 | meals, then 4 loaves split evenly, as both want 10 more |

This order is the choice of this one module, not of the framework (SRS 7.4). A model that wants another order uses another allocation module.

### 3. Versions and checks

- `subsistence` and `administrative_allocation` become version 2, as does the interface `household_demand`. `recipe` and the interfaces `production` and `allocation` stay at version 1.
- Both modules check `urgent` at install, as ticket 08 checks `wanted`. `subsistence` sets it, so for that module it must also be mutable and have no maximum.
- `village()` declares `urgent`, starting at 0, and uses the new versions.

## What changes from ticket 08

Ticket 08's village table still holds exactly. These of its tests are replaced, because the rule they check is gone:

- the single answer of 4, 2 and 1 for claims of 5, 3 and 2, and other exact shares that relied on largest remainders;
- ties going to the highest draw;
- `administrative_allocation` installing with only `wanted`.

## Design limits

- No third-party libraries (ADR 0001); no threads, clocks or unordered maps (ADR 0002).
- `econlab-kernel` and `econlab-model` do not change. If one must, stop and ask the user.
- `T` fits `i64`, as ticket 08 requires. The products in Scope 1 use `i128`, since they are not amounts.
- A day's cost grows no faster than `n log n` in the number of entities.

## Out of scope

Labour and batch sizes (see Why now); remembering what a household was owed; more than two levels of priority; money and prices; effects of hunger.

## Acceptance criteria

- [x] For claims of 5, 3 and 2 with 7 loaves, and 3, 3, 3 and 1 with 3 loaves, every `u` from 0 to 9 gives the shares in Scope 1's tables.
- [x] In any shortage, all the good is handed out, each household gets its exact share rounded up or down, and nobody gets more than `wanted`. This includes claims near the `i64` limit.
- [x] With needs of 3, 3, 3 and 1 and 3 loaves a day for 365 days, the last household eats on exactly the days when `u` is 0, 1 or 2, and between 75 and 145 loaves in all.
- [x] Both `reserve` examples in Scope 2 give the shares shown. While meals are not all covered, nobody receives anything for their reserve.
- [x] A loaf short of every meal, exactly every meal, and exactly everything wanted each give the right case of Scope 2.
- [x] A household holding part of today's need asks urgently for only the rest, and one holding all of it asks urgently for nothing.
- [x] An `urgent` above `wanted`, set by a test module, stops the simulation with an error, not a panic.
- [x] A missing `urgent`, or one of the wrong form, is refused at install by each module that uses it, naming the property. Listing a version 1 `household_demand` provider returns `MissingInterface`.
- [x] Inactive entities still take no part in either round.
- [x] Two runs with the same seed are identical, and another seed differs.
- [x] The village still matches ticket 08's table for 365 days, and all of tickets 02 to 08's other behaviours still hold.
- [x] `econlab-kernel` and `econlab-model` are unchanged.
- [x] `npm run check` passes.

## Progress

- [x] Leftover loaves are shared by chance (Scope 1 tables).
- [x] Households report what is for today, and the village declares it.
- [x] Meals are shared before savings (Scope 2 cases).
- [x] An urgent above wanted stops the simulation with an error.
- [x] Both modules check urgent at install.
- [x] Versions are 2, and a version 1 household_demand provider is refused.
- [x] Protection tests for shortages, 365 days, inactive entities and seeds. Reviewed and verified.
