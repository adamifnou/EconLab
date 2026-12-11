# 13: Money issued by an institution

**Status:** resolved
**Level:** Critical
**Blocked by:** 12
**SRS:** 3.2, 6.1, 6.2, 10.2, 15.3, 16.1, 16.3, 17.2, FR-28, AC-03, AC-04, AC-05, AC-10, AC-13, AC-16
**ADRs:** 0002, 0003, 0004, 0005, 0006
**Test seam:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

A model can name an institution, such as a central bank, that creates and destroys money by a rule in the manifest. Nothing else can.

## Why now

It is the first mechanism of Phase 2 (SRS 22). A growing population with a fixed amount of money would run short of it, so population needs this first.

## The idea

A new module, `issued_money`, replaces `fixed_money`. It does two jobs:

| Job | What it does |
|---|---|
| Policy | every period, creates new money for one type of entity, or takes money from that type and destroys it |
| Guard | refuses any transaction where money changes without the institution recording it |

The institution is one entity. It keeps two running totals, as properties:

| Property | Meaning |
|---|---|
| `issued` | all the money it ever created, including the money the world started with |
| `destroyed` | all the money it ever destroyed |

So at all times: **money held by everyone = `issued` - `destroyed`**.

## Scope

### 1. The module `issued_money`

Version 1, categories Finance and Institutions. It provides the interface `money` version 1, so `posted_prices` works with it unchanged. It conflicts with `fixed_money`.

| Parameter | Form |
|---|---|
| `property` | the name of the money property |
| `issuer` | the institution's type |
| `holder` | the type that receives new money, and gives it up when money is withdrawn |
| `amount` | a whole number: the money to issue each period, or to withdraw if negative; from `-i64::MAX` |
| `every` | the period: the calendar's unit or one of its periods |

None has a default, as these choices decide who gains from new money (SRS 6.2).

### 2. The policy

The process `issued_money/policy` runs in the `policy` phase, on the last tick of each period, as the kernel's periods already do. New money can therefore be spent the same day. It does nothing if the institution is not active, or if no `holder` is.

Only active holders take part. Let `n` be how many there are.

| | Issuing (`amount` above 0) | Withdrawing (`amount` below 0) |
|---|---|---|
| Total | exactly `amount` | the size of `amount`, or all that holders have, if less |
| Split | equally | in proportion to what each holds |
| Draw | `tick.random("issue").between(0, n - 1)` | `tick.random("withdraw").between(0, H - 1)`, where `H` is all that holders have; no draw if everything is taken |
| Property raised | `issued` | `destroyed` |
| Event kind | `issue` | `withdraw` |

- Shares are rounded by chance with the existing sharing code (ticket 09, Scope 1). Holders count in identifier order, and when issuing, each has a weight of 1.
- The money and the running total change in one transaction, whose source is the institution.
- If there is nothing to withdraw, there is no event.

| Example | Result |
|---|---|
| Issue 7 to three holders | 2, 2, 3 when `u` is 0; 2, 3, 2 when 1; 3, 2, 2 when 2 |
| Withdraw 4 from holders of 5, 3 and 0 | takes 2, 2, 0 when `u` is 0 to 3; 3, 1, 0 when 4 to 7 |
| Withdraw 10 from the same holders | takes 5, 3, 0, and `destroyed` rises by 8 |

Taking money in proportion means a withdrawal never takes more than someone has.

### 3. The guard

An invariant named `supply`, checked before every commit. Over the whole transaction:

- the total change in money equals the change in the institution's `issued` minus the change in its `destroyed`;
- neither `issued` nor `destroyed` falls;
- nobody holds less than 0, and an entity that is ended holds 0, exactly as in `fixed_money`.

Only the institution found at install counts. Another entity of its type has no authority.

Example, where A holds 10, B holds 5, `issued` is 15 and `destroyed` is 0:

| Transaction | Result |
|---|---|
| A pays B 4 | allowed |
| A gains 3 and `issued` rises by 3 | allowed |
| A loses 3 and `destroyed` rises by 3 | allowed |
| A gains 3, B loses 1, `issued` rises by 3 and `destroyed` by 1 | allowed |
| A gains 3 | refused |
| A gains 3 and `issued` rises by 2 | refused |
| `issued` rises by 3, and no money changes | refused |
| A loses 3 and `issued` falls by 3 | refused: a running total may not fall |
| A gains 3, and `issued` rises by 3 on another entity of the institution's type | refused |

### 4. Installing

The starting money counts as issued. If there is any, install records it in an `issue` event at tick 0, sourced from the institution, which sets `issued` to the total. It then adds the guard.

The module refuses to install, saying why, if:

- the money property or its total is one that `fixed_money` would refuse;
- `property` is `issued` or `destroyed`;
- the type `holder` does not exist or lacks the money property;
- the type `issuer` does not exist, or lacks `issued` or `destroyed` as a required, mutable whole number with a minimum of 0 or more and no maximum;
- there is not exactly one active entity of type `issuer`;
- that entity's `issued` or `destroyed` does not start at 0.

An unknown period, or a manifest without the phase `policy`, is refused by the kernel as today. `issuer` and `holder` may be the same type.

### 5. The guide

`docs/creating-worlds.md` gains a section on `issued_money`, with an example run by `cargo test`. Its advice on `fixed_money` and the order of modules is brought up to date.

## What the village shows

Each row is `money_village()` with a central bank, and `issued_money` in place of `fixed_money`. All run every day.

| Policy | After day `t` |
|---|---|
| Issue 10 to households | bakery 60, each household `t`, no unsold loaves |
| Issue 10 to the bakery | bakery 60, each household `t`, `5t` unsold loaves |

The money is the same, but when the bakery receives it first, it hires more work than it can sell. In both, `unmet` is 0.

Withdrawing 10 a day from the bakery starves the village:

| Day | Bakery | Each household | Loaves each eats | Unsold loaves | All money |
|---|---|---|---|---|---|
| 1 | 40 | 1 | 2 | 5 | 50 |
| 2 | 40 | 0 | 2 | 0 | 40 |
| 3 | 20 | 1 | 1 | 5 | 30 |
| 4 | 20 | 0 | 1 | 0 | 20 |
| 5 | 0 | 1 | 0 | 5 | 10 |
| 6 on | 0 | 1 | 0 | 5 | 10 |

From day 6 the bakery has nothing to withdraw. This is an outcome, not an error (SRS 16.4).

## What SRS 10.2 asks of an institution's function

| | |
|---|---|
| Identifier and version | `issued_money` 1 |
| Inputs | its parameters and what holders have |
| Preconditions | an active institution and at least one active holder |
| Permission | only the institution's totals can justify a change in money |
| State changes and payments | Scope 2 |
| Phase | `policy` |
| Failure | a total above `i64::MAX` stops the simulation with an error |

## Design limits

- `econlab-kernel`, `econlab-model`, `village()`, `money_village()` and the other modules' behaviour do not change. If one must, stop and ask the user. Sharing `fixed_money`'s code is fine.
- The module keeps its state in the world (ADR 0005), so saves need no change.
- The guard's cost grows with the transaction's own changes (times the logarithm of their number at most), never with the world. Its sums use `i128`.
- Each time the policy runs, its cost grows no faster than the number of entities.

## Out of scope

Issuing a percentage; several rules, or rules that change during the run; several institutions or kinds of money; banks that lend, interest and bonds; taxes; prices that adjust; growing populations.

## Known limits

- New money is a gift and a withdrawal takes without payment, as there is nothing to buy or sell in exchange until Phase 3.
- The guard sees what changed, not which module did it. A module that raised the institution's `issued` itself could create money. Modules are trusted code, and the event would show it.
- Prices are still fixed, so new money does not raise them. That is the next ticket.
- The policy starts on the first period and has no announcement or effective tick, which SRS 10.3 asks of every policy. A policy that starts or changes during the run needs them.

## Acceptance criteria

- [x] Every row of Scope 2's examples gives the result shown, for every `u`.
- [x] Every row of Scope 3's example gives the result shown. A refusal names `issued_money/supply` and changes nothing.
- [x] Both tables in *What the village shows* hold: the first for 365 days, the second for 30.
- [x] After every day of each run, and of one that withdraws from households, the money held by everyone equals `issued` - `destroyed`.
- [x] Each issue or withdrawal is one event, with the kind, source, amounts and running total of Scope 2. The starting money is one `issue` event at tick 0, and a world that starts with none has no such event.
- [x] With `every` set to a 7-day period, money changes on days 7, 14 and so on only.
- [x] With an inactive or ended institution, no active holder, an `amount` of 0 or nothing to withdraw, the day completes with no event and no change. Inactive holders are passed over.
- [x] The institution can receive its own new money, and it counts in the total.
- [x] Amounts near the `i64` limit work, and passing it stops the simulation with an error, not a panic.
- [x] Each reason to refuse in Scope 4 returns `ManifestError::Install` with a message naming the cause. Listing it with `fixed_money` returns `Conflict`.
- [x] The guard also covers types with the money property that are registered after it.
- [x] A run saved and loaded after day 10 matches an uninterrupted one on each day to 30, events included, and still refuses unrecorded money.
- [x] Two runs with the same seed are identical, and another seed differs where shares are rounded.
- [x] `econlab-kernel` and `econlab-model` are unchanged, and all of tickets 02 to 12's behaviours still hold.
- [x] The guide's new example runs in `cargo test`.
- [x] `npm run check` passes.

## Progress

- [x] 1. Installs, and counts the starting money as issued.
- [x] 2. Issues money in equal shares.
- [x] 3. Withdraws money in proportion to holdings.
- [x] 4. Refuses money the institution did not record.
- [x] 5. Refuses a world it cannot run.
- [x] 6. Only the institution found at install runs the policy.
- [x] 7. Village tables, periods, limits, saves and the guide.
- [x] Reviewed by `reviewer` and `economist` (no blocking findings) and verified by a fresh `qa`.
