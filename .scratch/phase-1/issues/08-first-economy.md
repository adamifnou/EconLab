# 08: A first economy, without money

**Status:** resolved
**Level:** Critical
**Blocked by:** 07
**SRS:** 2.1, 3.1 (Layer 4), 3.2, 4.4, 7.2, 8.1, 8.3, 9.1, 9.5, 12.2, FR-09, FR-10, FR-11, AC-01, AC-02, AC-05, AC-08, AC-13
**ADRs:** 0001, 0002, 0003, 0004, and 0005 (new, see Scope 6)
**Test seam:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

A small village runs for a year: households work, a bakery turns their work into bread, the bread is shared out, and households eat it. There is no money, and the kernel does not change.

## The idea

Three real modules, each replaceable by editing the manifest:

| Module | Category | Job |
|---|---|---|
| `subsistence` | Behavior | households work, decide how much they want, and eat |
| `recipe` | Production | producers turn labour into a good |
| `administrative_allocation` | Allocation | assigns labour to producers and shares out the good |

Modules never call each other. They meet only in the world: one leaves stock or a property there, and another reads it later in the tick. Everything therefore stays in the world, so processes remain stateless and a checkpoint needs nothing extra.

Allocation covers both labour and the good so that a later posted-price module can replace it alone, paying wages and charging prices.

## Scope

### 1. New package

`crates/mechanisms` (`econlab-mechanisms`) depends only on `econlab-kernel` and `econlab-model`. It is SRS 3.1's Layer 4.

### 2. One day

All processes run every `day`, so the manifest's calendar must have a unit or period called `day`. They run in this order:

| Phase | Process | Event kind | What happens |
|---|---|---|---|
| `planning` | `subsistence/work` | `work` | each household gains its `hours` of labour and sets `wanted` |
| `planning` | `administrative_allocation/labour` | `assign` | households give their labour to producers |
| `production` | `recipe/produce` | `produce` | producers turn labour into the good |
| `allocation` | `administrative_allocation/goods` | `allocate` | producers give the good to households |
| `consumption` | `subsistence/eat` | `consume` | households eat and set `unmet` |

- `consumption` is a new phase, because SRS 12.2's list has no place for eating. `standard_phases()` is unchanged; the village's manifest adds it after `settlement`.
- Only active entities take part.
- Each process run makes at most one transaction. If there is nothing to change, it records no event. A property is set only if its value changes.
- A refused operation is returned as the process's error, which stops the simulation.
- Amounts use checked arithmetic. An overflow is a process error.

### 3. What the modules share

- **Household properties**, declared by the manifest. All are required whole numbers with a minimum of 0 or more.

| Property | Set by | Meaning |
|---|---|---|
| `need` | the manifest | how much of the good it eats a day |
| `hours` | the manifest | how much labour it offers a day |
| `wanted` | behavior | how much it asks for today |
| `unmet` | behavior | how much of today's need it could not eat |

- **Interfaces**, all version 1: `subsistence` provides `household_demand`, `recipe` provides `production`, and `administrative_allocation` provides `allocation` and requires `household_demand`. The requirement makes it be listed after `subsistence`, so labour exists before it is assigned.

### 4. The modules

**`subsistence`**. Parameters: `household` (a type), `labour` and `good` (resources), and `reserve` (a whole number from 0, default 0: how much it tries to have left after eating).

- `wanted = need + reserve - held`, or 0 if that is negative.
- It eats `need`, or all it holds if that is less. `unmet` is the difference. Being hungry has no further effect yet.

**`recipe`**. Parameters: `producer` (a type), `labour` and `good` (resources), and `labour_per_batch` and `good_per_batch` (whole numbers from 1).

- Each producer makes as many whole batches as its labour allows. Labour left over expires at the end of the day (SRS 4.6).

**`administrative_allocation`**. Parameters: `household` and `producer` (types), `labour` and `good` (resources).

- *Labour:* in identifier order, the first household gives all its labour to the first producer, the second to the second, and so on, starting again after the last producer. With no producer, nothing is assigned.
- *The good:* let `A` be all that producers hold and `W` all that households want.
  - If `A >= W`, every household gets what it wants.
  - Otherwise each gets `wanted × A / W` rounded down. The units left over go one each to the households with the largest remainders. Ties go to the highest `tick.random("ties").for_entity(id).next_u64()`, then the lowest identifier, so a shortage does not always hit the same household.
  - Producers are emptied in identifier order.

Example: 7 loaves for households wanting 5, 3 and 2 gives exact shares of 3.5, 2.1 and 1.4, so they get 4, 2 and 1.

**Installing.** A module refuses to install, saying why, if:

- a type, resource or property it uses does not exist;
- a property it uses is not as Scope 3 says, or one it sets is immutable or has a maximum;
- two of its types, or its two resources, are the same;
- a resource it transfers is not transferable, or one it transforms is not transformable.

`administrative_allocation` uses only the property `wanted`.

### 5. The village

`village()` returns a manifest that works with `catalogue()`:

- 10 households, each with `need` 3 and `hours` 8, and 1 bakery;
- `labour` in hours (not storable) and `bread` in loaves (storable), starting at none;
- 8 hours make 4 loaves; `reserve` is 0;
- all three modules, every other category absent, and any fixed seed.

Each day, 80 hours make 40 loaves and 30 are eaten. So after day `t`:

| | |
|---|---|
| Bakery | `10t` loaves |
| Households | 0 loaves, `unmet` 0 |
| Labour held | 0 |
| Labour since the start | `80t` in, `80t` out |
| Bread since the start | `40t` in, `30t` out |

### 6. Decision record

The Master adds `docs/adr/0005`: modules share data through the world and never call each other, since changing this later changes every module.

## Interface

```rust
// econlab_mechanisms

/// Every module in this package.
pub fn catalogue() -> Vec<Module>;

/// The smallest complete economy: work, production, sharing and eating, without money.
pub fn village() -> Manifest;
```

## Design limits

- No third-party libraries (ADR 0001).
- No threads, clocks or unordered maps (ADR 0002).
- `econlab-kernel` and `econlab-model` do not change. If one must, stop and ask the user.
- A day's cost grows no faster than `n log n` in the number of entities.

## Out of scope

Money, prices and wages; a second behavior or production module; the effects of hunger; births and deaths; materials and machines; several goods; contracts of employment; storage limits; checkpoints; browser bindings and benchmarks.

## Acceptance criteria

- [x] The village runs 365 days with no error, and matches Scope 5's table every day (AC-01, AC-13).
- [x] A normal village day records exactly the five events of Scope 2, in that order.
- [x] In a shortage, households get the shares in Scope 4, including the 5, 3 and 2 example. All the good is handed out and nobody gets more than they wanted.
- [x] Tied households share the leftovers differently on different days, as the random draws say.
- [x] `unmet` is right in a shortage, and returns to 0 once there is enough.
- [x] A `reserve` is built up and then kept, and a household that already holds enough asks for nothing.
- [x] Only whole batches are made, and leftover labour expires.
- [x] Labour is assigned in turn to several producers, and the good is taken from them in identifier order.
- [x] Inactive entities take no part. With no producers, no households, no labour or no bread, the day still completes.
- [x] An amount too large for `i64` stops the simulation with an error, not a panic.
- [x] Each reason to refuse installation returns `ManifestError::Install` with a message naming the cause, and listing allocation before behavior returns `MissingInterface`.
- [x] Replacing `administrative_allocation` with a test module that provides `allocation`, by changing only the manifest and catalogue, runs and gives different results.
- [x] Two runs of a village with a shortage give identical stocks, flows and events. Another seed gives different ones.
- [x] `docs/adr/0005` records the choice.
- [x] `econlab-kernel` and `econlab-model` are unchanged, and all of tickets 02 to 07's behaviours still hold.
- [x] `npm run check` passes.

## Progress

- [x] The village runs a year and matches the table every day (shortages still refused).
- [x] A shortage is shared in proportion to what is wanted.
- [x] Ties for leftover units go by random draw.
- [x] Protective tests: events, `unmet`, reserve, batches, several producers, inactive entities, empty days, overflow, replacement, determinism.
- [x] A module refuses a missing type, resource or property.
- [x] A module refuses a property of the wrong form.
- [x] A module refuses two types or two resources that are the same.
- [x] A module refuses a resource it cannot transfer or transform. All behaviours built; review next.
- [x] Review round 1: test gaps closed; `recipe` needs only its labour transformable.
- [x] Fresh QA verification passed.

## Notes for later tickets

From the economics review. The code follows this ticket; these are limits of its rules:

- The random draw breaks only exact ties, so in a lasting shortage a household with a small claim can get nothing every day. Needs of 3, 3, 3 and 1 with 3 loaves a day always leave the last with none.
- In a shortage, topping up a `reserve` counts as much as today's need, so one household can save while another goes hungry.
- Labour is shared out without regard to batch size, so many small producers can each hold too little to make anything.
