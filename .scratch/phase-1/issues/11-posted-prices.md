# 11: Wages and prices

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 10
**SRS:** 3.1 (Layer 4), 3.2, 5.3, 6.3, 9.1, 9.2, 9.3, 9.5, 16.1, 16.3, 16.4, 17.2, FR-05, FR-06, FR-11, AC-02, AC-03, AC-04, AC-05, AC-08, AC-13
**ADRs:** 0001, 0002, 0003, 0004, 0005, 0006
**Test seam:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

The village can run on money: the bakery pays for work, and households pay for bread. Switching between sharing by rule and buying by price needs only a different manifest.

## Why now

This is the second of Phase 1's two allocation mechanisms, and the first module that pays. With it, the same village runs with money and without, which is Phase 1's exit criterion.

## The idea

A new module, `posted_prices`, replaces `administrative_allocation`. It runs two markets a day, and both follow the same rule:

| Market | Sellers | Offer | Buyers | Demand | Price |
|---|---|---|---|---|---|
| Labour | households | all the labour they hold | producers | all the labour they can afford | `wage` |
| Good | producers | all the good they hold | households | what they want, up to what they can afford | `price` |

The manifest sets `wage` and `price`, and they never change.

## Scope

### 1. The market rule

Let `D` be everything demanded and `S` everything offered. The amount traded is the smaller of the two.

- The side with the smaller total (or both, if equal) trades everything it asked for.
- The other side is rationed: each gets its share of the amount traded, in proportion to its demand or offer. Shares are rounded by chance, exactly as ticket 09's Scope 1, with one draw `u = tick.random("rationing").between(0, T - 1)`, where `T` is that side's total.
- Buyers and sellers are then paired in identifier order. Who is paired with whom makes no difference, as everyone pays the same price.
- Each buyer pays the price times the amount it gets. Each seller receives the price times the amount it gives.
- What is not traded stays where it is. Nothing carries over to the next day as an order.

Only active entities take part. *Can afford* means money divided by the price, rounded down.

**Goods and money change hands in the same transaction**, one per market per day. So nobody ever owes anything: unpaid wages would be a debt, and debts come in Phase 3.

Example: a price of 2, and households as follows.

| Household | Wants | Money | Demand | With 7 loaves for sale |
|---|---|---|---|---|
| 1 | 5 | 20 | 5 | gets 5, pays 10 |
| 2 | 3 | 4 | 2 | gets 2, pays 4 |
| 3 | 2 | 1 | 0 | gets 0, pays 0 |

With 3 loaves for sale instead, they get 2, 1 and 0 when `u` is 0 to 5, and 3, 0 and 0 when `u` is 6.

Example: two producers hold 3 and 2 loaves, and 4 are wanted. They sell 2 and 2 when `u` is 0 to 2, and 3 and 1 when `u` is 3 or 4.

The good is rationed by what households can pay for, not by hunger, so `urgent` plays no part. A shop does not know who is hungry. A model that wants meals first uses `administrative_allocation`.

### 2. The module `posted_prices`

Version 1, category Allocation. It provides `allocation` version 1, requires `household_demand` version 2 and `money` version 1, and conflicts with `administrative_allocation`.

| Parameter | Form |
|---|---|
| `household`, `producer` | types |
| `labour`, `good` | resources |
| `money` | the name of the money property, on both types |
| `wage`, `price` | whole numbers from 1, with no default: money per unit of labour and of the good |

| Phase | Process | Event kind | What happens |
|---|---|---|---|
| `planning` | `posted_prices/labour` | `hire` | the labour market |
| `allocation` | `posted_prices/goods` | `sell` | the market for the good |

As in ticket 08, a process with nothing to change records no event, a property is set only if its value changes, arithmetic is checked, and a refused operation is the process's error.

**Installing.** The module makes the same checks as `administrative_allocation`, except for `urgent`. It also refuses, naming the property, if:

- either type lacks the `money` property, or has it in another form than a required, mutable whole number with a minimum of 0 or more and no maximum;
- `money` names the property `wanted`.

### 3. The village with money

`money_village()` returns `village()` with these differences:

- `money` on both types: the bakery starts with 60 and each household with 0;
- `fixed_money` listed, and `posted_prices` in place of `administrative_allocation`, with a wage of 1 and a price of 2;
- 2 hours make 1 loaf, instead of 8 making 4, so that paid hours are not lost to part batches.

Each day, the bakery's 60 hires 60 of the 80 hours offered, 6 from each household. That makes 30 loaves, which the households buy with the 60 they earned. So after every day:

| | |
|---|---|
| Money | bakery 60, households 0 |
| Bread held | none |
| `unmet` | 0 |
| Labour since the start | `80t` in, `80t` out (20 a day unsold) |
| Bread since the start | `30t` in, `30t` out |

Without money, the same village bakes 10 loaves a day that nobody needs.

**Other prices give other outcomes**, and none of them is an error (SRS 16.4):

| Price | What happens |
|---|---|
| 2 | Every day is as above. |
| 3 | Wages of 60 buy only 20 loaves. Each household is 1 loaf short every day, while the bakery has `10t` unsold loaves. |
| 1 | Sales do not cover wages. The bakery ends days 1 to 6 with 30, 15, 7, 3, 1 and 0. From day 6, nobody eats, while the households hold all 60. |

## Interface

```rust
// econlab_mechanisms

/// The village with money: the bakery pays wages, and households buy their bread.
pub fn money_village() -> Manifest;
```

`catalogue()` also returns `posted_prices`.

## What SRS 6.3 and 9.2 ask of a market

| | |
|---|---|
| Participants | active entities of the two types |
| Access | everyone, without conditions |
| Order submission | none: demands and offers are read from the world each day |
| Matching | Scope 1 |
| Price formation | none: posted by the manifest |
| Settlement | money changes hands directly, with no account or authority needed |
| Unfilled orders | dropped |
| Failure | cannot arise from lack of money, since nobody demands more than it can afford |
| Accounting entries | the payer's decrease and the payee's increase (ticket 10) |

## Design limits

- No third-party libraries (ADR 0001); no threads, clocks or unordered maps (ADR 0002).
- `econlab-kernel`, `econlab-model`, the other modules' behaviour and `village()` do not change. If one must, stop and ask the user. Moving the sharing code so that both allocation modules use it is fine.
- Both markets run the same code.
- A day's cost grows no faster than `n log n` in the number of entities. A market makes at most one transfer per buyer and seller, and sets each one's money at most once.

## Out of scope

Prices or wages that change, or differ between producers; profits paid out to owners; producers deciding how much to make; contracts, skills and job search; credit and unpaid wages; taxes; several goods; checkpoints.

## Known limits

- A producer hires all it can afford, even with unsold stock. It slows down only when its money runs out.
- Profits have nowhere to go, as producers have no owners yet.
- `posted_prices` cannot check that its money property is the one `fixed_money` guards. Its own payments balance either way.

## Acceptance criteria

- [ ] `money_village()` matches Scope 3's table after each of 365 days, with a total of 60 in money every day.
- [ ] Prices of 3 and 1 give the outcomes in Scope 3's table.
- [ ] The household and producer examples in Scope 1 give the shares and payments shown, for every `u`.
- [ ] When producers cannot afford all the labour offered, hours are shared in proportion to those offered. When they can, all are hired. With several producers, hours are shared in proportion to what each can afford.
- [ ] Nobody gets more than it wants or can afford, or sells more than it holds. Nobody's money falls below 0. Money that does not buy a whole unit is kept.
- [ ] In each market, the labour or good and the money change hands in one transaction. A normal day records exactly `work`, `hire`, `produce`, `sell` and `consume`, in that order.
- [ ] Inactive entities take no part and keep their money. With no producers, no households, no labour, no bread or no money, the day still completes.
- [ ] Amounts near the `i64` limit trade correctly, and a total above it stops the simulation with an error, not a panic.
- [ ] Each reason to refuse installation returns `ManifestError::Install` with a message naming the cause. Listing the module before `fixed_money` or `subsistence` returns `MissingInterface`, and listing it with `administrative_allocation` returns `Conflict`.
- [ ] Two runs with the same seed are identical, and another seed differs in a shortage.
- [ ] `econlab-kernel` and `econlab-model` are unchanged, `village()` behaves as before, and all of tickets 02 to 10's behaviours still hold.
- [ ] `npm run check` passes.

## Progress

- `posted_prices` and `money_village()`: the village runs on money for a year. The unsold hours also record the kernel's own `expire` event, after the five processes.
- `posted_prices` refuses to install over what it cannot use, or before what it needs.
- Examples, other prices, both markets, inactive entities, limits and determinism (all passed at once).
