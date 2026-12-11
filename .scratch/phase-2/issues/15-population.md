# 15: Population

**Status:** resolved
**Level:** Critical
**Blocked by:** 14
**SRS:** 3.2, 4.2, 5.3, 7.5, 12.1, 15.3, 16.1, 16.2, 16.4, 17.2, FR-30, AC-03, AC-04, AC-05, AC-08, AC-10, AC-13, AC-18
**ADRs:** 0002, 0003, 0004, 0005, 0006
**Test seams:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`; for Scope 1 only, that of `econlab-model`, from `crates/model/tests/`.
**Test command:** `cargo test`

## Goal

People are born, grow up, leave home, grow old and die, at rates set in the manifest. What the dead held passes to their heirs.

## Why now

It is the third mechanism of Phase 2 (SRS 22). Until now, every village has had the same households for ever.

## The idea

A new module, `population`, adds people. The other modules still see only households, so none of them changes:

- each **person** is an entity that lives in a household;
- the household still works, eats and holds the money and goods;
- the module sets each household's `need` and `hours` to the total of its members.

How much someone eats, works, gives birth and risks dying depends on age. The manifest gives these as a table, with one entity per row:

| `from` | `births` | `deaths` | `need` | `hours` |
|---|---|---|---|---|
| 0 | 0 | 200 | 2 | 0 |
| 20 | 5000 | 300 | 3 | 8 |
| 65 | 0 | 6000 | 2 | 0 |

A person uses the row with the highest `from` that is not above their age in years. `births` and `deaths` are chances per 100,000 per year.

## Scope

### 1. The calendar, for modules

`econlab-model` gains `Setup::ticks(&self, name: &str) -> Option<u64>`: the length in ticks of the calendar's unit (1) or of one of its periods, and `None` for any other name.

### 2. The module `population`

Version 1, category Demographics. It provides and requires nothing, and works with or without money.

| Parameter | Form |
|---|---|
| `person`, `household`, `ages` | types: people, households, and rows of the table above |
| `recipient` | a type with one active entity, which inherits when there are no heirs, such as the state |
| `good` | the resource that households store |
| `money` | the name of the money property; none by default |
| `year` | the calendar's unit or period that is one year |
| `every` | the unit or period after which the module runs; `year` must be a whole number of these |
| `adult_age` | in years, from 1 |

| Type | Properties it must have |
|---|---|
| `person` | `born`: a required, immutable whole number, the tick of birth, 0 or below for those alive at the start; `home` and `parent`: optional, mutable references |
| `household` | `need`, `hours`: required, mutable whole numbers with a minimum of 0 and no maximum |
| `ages` | `from`, `births`, `deaths`, `need`, `hours`: required whole numbers with a minimum of 0; `births` and `deaths` at most 100,000 |

### 3. Installing

People who start without a `home` are placed in the active households in turn, in identifier order: the first person in the first household, and so on, starting again after the last. Each household's `need` and `hours` are then set. This is one event of kind `settle` at tick 0.

It refuses, saying why, if:

- a type, property, resource or period is missing or has the wrong form, or two of the types named are the same, except that `recipient` need only differ from `person`, `household` and `ages`;
- `good` is not transferable;
- `money` is given, and the household or recipient type lacks it as a required, mutable whole number with a minimum of 0 and no maximum;
- there is not exactly one active entity of type `recipient`;
- no row starts `from` 0, or two rows start from the same age;
- a person starts with `born` above 0, or an active household has nobody living in it.

### 4. Each run

The process `population/life` runs in the `demographics` phase, on the last tick of each `every`. Only active people take part, in identifier order in each step.

A run covers the period just ended. With `Y` ticks in a year, a person's **age** at tick `t` is `(t - 1 - born) / Y`, rounded down (at install, or if just born, at least 0). An **adult** is at least `adult_age`.

| Step | Who | What happens | Event kind |
|---|---|---|---|
| 1. Leave | adults whose home has another adult and who were not yet adults at the previous run | they found a new household, with the type's default values, and move there | `leave` |
| 2. Die | by chance | Scope 5 | `death` |
| 3. Give birth | by chance, adults or not | a person is born: `born` this tick, `parent` the one giving birth, `home` theirs | `birth` |
| 4. Count | | each household's `need` and `hours` are set to its members' totals | `count` |

- Each leaving, death and birth is one transaction, whose source is the person concerned. Step 4 is one transaction, with no source, and no event if nothing changes.
- Someone who dies does not give birth. A newborn first faces these chances at the next run.

**The chances.** With `n` runs in a year, `R = Y / n` ticks between runs, and `p` from the person's row:

| | Draw | It happens if the draw is below |
|---|---|---|
| Birth | `tick.random("birth").for_entity(person).between(0, n * 100000 - 1)` | `p` |
| Death | `tick.random("death").for_entity(person).between(0, n * 100000 - k * p - 1)` | `p` |

`k` is the number of runs already survived at this age: the remainder of `(t - 1 - born) / Y`, divided by `R` and rounded down. So over a year, the chance of dying is exactly `p`, and the expected number of births is exactly `p / 100000`, however often the module runs.

### 5. Death and inheritance

In the same transaction, the person is ended. If their household still has an adult, nothing else happens: the household keeps what it has. Otherwise it closes:

1. **Children left there** move together to the home of the dead person's oldest living adult child. If there is none, they move to another active household, by the draw `tick.random("orphans").for_entity(person).between(0, number of households - 1)`, in identifier order. If there is no other household, they stay and it doesn't close.
2. **Heirs** are the first of these groups with anyone living in it:
   - the children just moved and the dead person's other children;
   - their siblings, who are the people with the same `parent`;
   - their parent.

   Money and `good` are each split equally between them by the sharing code of ticket 09, in identifier order, with the draws `tick.random("money")` and `tick.random("goods")`, each `.for_entity(person).between(0, number of heirs - 1)`. A share goes to the household where the heir now lives. Nothing is drawn for an amount of 0.
3. With no heirs, all of it goes to the recipient, such as the state.
4. The household is ended.

"Living" means active. Of children born on the same tick, the one created first is the oldest.

| A household of one adult, with 100 money and 7 loaves, where the adult dies and | Result |
|---|---|
| they have no living children, siblings or parent | the recipient gets 100 and 7 |
| they have no children, but a sibling and their parent live elsewhere | the sibling's household gets 100 and 7 |
| they have no children or siblings, but their parent lives elsewhere | the parent's household gets 100 and 7 |
| a grown child lives elsewhere | that child's household gets 100 and 7 |
| two children aged 5 and 3 live there, and a grown child lives elsewhere | both children move in with the grown child, whose household gets 100 and 7 |
| two children aged 5 and 3 live there, and there are no others | both move to one household, chosen by chance, which gets 100 and 7 |
| two grown children live in different households | each household gets 50; one gets 4 loaves and the other 3 |
| another adult lives there | the household keeps 100 and 7 |

### 6. The guide

`docs/creating-worlds.md` gains a section on `population`, with an example run by `cargo test`. It says that a new household starts with its type's default values, so a world with `adjusting_prices` should give `wage` a sensible default.

## Examples

With `Y` = 360 ticks and one adult per household, in an otherwise empty world:

| `deaths` | Every | Result |
|---|---|---|
| 100,000 | 360 | everyone dies on tick 360 |
| 100,000 | 30 | everyone is dead by tick 360, and some die earlier |
| 0 | 30 | nobody ever dies |

Each of 10,000 people aged 30, with `deaths` at 50,000, has the same chance of dying in a year, whether it runs every 360 ticks, every 30 or every one.

`money_village()` with one adult per household who needs 3 and works 8 hours, and no births or deaths, matches `money_village()` without `population` every day of a year: money, stocks and `unmet`.

## Interface

`catalogue()` also returns `population`, and `Setup` gains `ticks`. Nothing else public changes.

## Design limits

- Apart from `Setup::ticks`, `econlab-kernel`, `econlab-model`, `village()`, `money_village()` and the other modules' behaviour do not change. If one must, stop and ask the user.
- The module keeps its state in the world (ADR 0005), so saves need no change. Whole numbers only.
- A run's cost grows no faster than the number of entities, times the logarithm of it, with one pass over the world rather than one per person. Each death that closes a household may add one more pass.

## Out of scope

Couples and marriage; men and women as separate kinds of people; migration; health; schooling; wills and inheritance taxes; death from hunger; deciding whether to have children; a faster engine for ended entities (a later ticket).

## Known limits

- Each child has one parent. For a steady population, each person has about one child on average, so a rate taken from real figures for women must be halved.
- Going hungry kills nobody, and prices don't affect births.
- Grandchildren don't inherit from a grandparent whose child died first, nor nephews and nieces from an aunt or uncle.
- People alive at the start have no known parent, so they have no siblings who could inherit.
- Households may store only `good`. If a closing household holds another resource, the simulation stops with an error.
- Ended people and households stay in the world, so long runs slow down. A later ticket deals with this.
- People's ages only move at a run, so `need` and `hours` change at most once per `every`.

## Acceptance criteria

- [x] `Setup::ticks` gives the length of the unit and of each period, and nothing for another name.
- [x] Installing places people and sets `need` and `hours` as in Scope 3, in one `settle` event.
- [x] Each row of the age table applies from exactly its age, at a birthday on a run and between runs.
- [x] A child leaves home at the first run as an adult if another adult stays, once only, and otherwise stays.
- [x] Every row of Scope 5's table gives the result shown, with each death one transaction. Where shares or orphans are drawn, each draw gives the result of Scope 5's rule. With no other household, orphans stay.
- [x] Both examples of *Examples* with numbers hold: the table, and the village that matches.
- [x] For each of the three frequencies, deaths among the 10,000 in one year are within 4 standard deviations (200) of 5,000. With `births` at 50,000 from age 20 and no deaths, births are within 283 of 5,000.
- [x] Over 50 years of a world of 1,000 people with births and deaths at every age, run monthly, for seeds 1 to 3: the number of living people always equals the starting number plus `birth` events minus `death` events; and total births and deaths are each within 4 times the square root of the number expected, summing the chances of the people alive at each run.
- [x] In that world, with money and goods, the totals never change, every living person's home is an active household, every active household has a living member, and `need` and `hours` equal the members' totals after every run.
- [x] A village with `population` runs for 5 years with births and deaths, with `administrative_allocation`, `posted_prices` and `adjusting_prices`, and with `fixed_money` and `issued_money`, without errors.
- [x] When everyone dies, the day still completes and the recipient holds everything.
- [x] Inactive people keep their place, and are not counted, born to or killed.
- [x] Amounts near the `i64` limit work, and passing it stops the simulation with an error, not a panic.
- [x] Each reason to refuse in Scope 3 returns `ManifestError::Install` with a message naming the cause. It also installs in `village()`, which has no money.
- [x] A run saved and loaded midway matches an uninterrupted one on every later day, events included, with births, deaths and a closed household before and after.
- [x] Two runs with the same seed are identical, and another seed differs.
- [x] `econlab-kernel` is unchanged, and all of tickets 02 to 14's behaviours still hold.
- [x] The guide's new example runs in `cargo test`.
- [x] `npm run check` passes.

## Progress

- [x] 1. `Setup::ticks`
- [x] 2. installing: placing people, `settle`
- [x] 3. counting by age at each run
- [x] 4. leaving home
- [x] 5. dying, and closing a household (no heirs yet)
- [x] 6. heirs
- [x] 7. children left behind
- [x] 8. births
- [x] 9. refusals
- [x] acceptance tests for chances, the 50-year world, villages, saves and edges
- [x] 10. a home must be an active household; the guide
- [x] review: inactive members move out of a closing household
- Ruling (not in the ticket): when a household closes, its inactive members move with the children left there, or stay if they stay; they never inherit. Recorded in the guide.
