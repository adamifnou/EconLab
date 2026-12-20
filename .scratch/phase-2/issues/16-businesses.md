# 16: Businesses that open, grow, shrink and close

**Status:** resolved
**Level:** Critical
**Blocked by:** 15
**SRS:** 3.2, 5.3, 8.2, 8.3, 8.5, 12.1, 15.3, 16.1, 16.4, 17.2, FR-31, AC-03, AC-04, AC-05, AC-08, AC-10, AC-13, AC-19
**ADRs:** 0002, 0003, 0004, 0005, 0006
**Test seams:** the public interface of `econlab-mechanisms`, called natively from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

Households found businesses with their own money. A business that sells well invests in capital and hires more. One that sells badly lets its capital wear out. One that runs out of money closes. Owners receive the profits, and when a business closes they get what is left.

## Why now

It is the fourth mechanism of Phase 2 (SRS 22). Ticket 14 left a known limit: a village whose bakery runs out of money stops for good. New businesses are the remedy.

## The idea

A new module, `business`, runs the producers of a world as businesses. It works beside `recipe` and either price module, and leaves their behaviour unchanged.

- **Capital** is a resource that the business holds. Each unit lets it employ `hours_per_capital` hours of labour a day: this is its **capacity**.
- **Hiring.** Each day the module sets how many hours each business may hire, through a new optional cap in the labour market.
- **Investing.** Hours hired above capacity are turned into capital, before `recipe` turns the rest into the good. Growth therefore needs labour to spare: a business already employing every hour on offer can only replace worn capital. So capital is made by an explicit transformation, never from nothing (SRS 8.3).
- **Profits.** At each run, a business keeps enough money for its next day's hiring and pays the rest to its owner.

| | Grows | Shrinks | Closes |
|---|---|---|---|
| When | it sold everything it had | it kept some unsold | its money is below `close_below` at a run |
| What happens | it hires above capacity and builds capital | it doesn't invest, and its capital wears | its money and goods go to its owner, its capital to the recipient, and it ends |

Capital follows SRS 8.2: `K(t+1) = K(t) + investment − wear`.

## Scope

### 1. A hiring cap in the labour market

`posted_prices` and `adjusting_prices` gain one optional parameter, `hiring`: the name of a producer property. When it is set, a producer demands at most that many hours of labour, besides what it can afford. When it is null, which is the default, nothing changes. Their versions stay at 1.

### 2. The module `business`

Version 1, category Ownership. It requires `money` version 1, `production` version 1 and `allocation` version 1, so it is listed after them, and `build` runs after the labour market.

| Parameter | Form |
|---|---|
| `producer`, `owner` | types: the businesses, and the households that own them |
| `recipient` | a type with one active entity, such as the state. It receives what an owner cannot. |
| `labour`, `good`, `capital` | resources. `capital` must be storable, transformable and transferable. |
| `money` | the name of the money property |
| `hours_per_capital` | hours of labour one unit of capital employs each day, from 1 |
| `labour_per_capital` | hours of labour that make one unit of capital, from 1 |
| `invest` | percentage of capacity hired above it when the business sold out, from 0 to 100 |
| `wear` | chance per 100,000 that a unit of capital wears out at a run, up to 100,000 |
| `keep_per_hour` | money kept per hour the business will hire tomorrow |
| `close_below` | a business with less money than this at a run closes; from 0 |
| `stake` | money a household pays to found a business, from 1 |
| `founding` | chance per 100,000 that a household able to pay founds one at a run |
| `every` | the unit or period after which the run happens |

| Type | Properties it must have |
|---|---|
| `producer` | `owner`: an optional, mutable reference. `hiring`: a required, mutable whole number with a minimum of 0 and no maximum. `money`: as in `fixed_money`. |
| `owner` | `money`, as in `fixed_money` |
| `recipient` | `money`, as in `fixed_money` |

### 3. Each day

| Phase | Process | What happens |
|---|---|---|
| `policy` | `business/plan` | each active business sets `hiring` |
| `planning`, after the labour market | `business/build` | hours above capacity become capital |

**Plan.** With `C` the capital held, capacity is `C × hours_per_capital`. A business that holds none of `good` sold out, so it also hires to invest: `invest`% of capacity, rounded down, but at least `labour_per_capital`. Otherwise it hires only to capacity.

**Build.** Of the labour it holds, whatever is above capacity becomes capital, in whole units of `labour_per_capital`, in one transformation. The rest is left for `recipe`.

These are one transaction each, kinds `plan` and `build`, with no source. Each makes no event if nothing changes.

Example: capital 4, `hours_per_capital` 2, `invest` 25, `labour_per_capital` 2.

| Unsold goods | Capacity | Hiring | Hired | Built | Left for `recipe` |
|---|---|---|---|---|---|
| 0 | 8 | 10 | 10 | 1 capital | 8 |
| 0 | 8 | 10 | 7 | nothing | 7 |
| 3 | 8 | 8 | 8 | nothing | 8 |
| 0, with capital 0 | 0 | 2 | 2 | 1 capital | 0 |

### 4. Each run

The process `business/run` runs in the `settlement` phase, on the last tick of each `every`. Only active businesses and households take part, in identifier order in each step.

| Step | Who | What happens | Event kind |
|---|---|---|---|
| 1. Wear | each business | each unit of capital wears out with chance `wear` / 100,000. The total is drawn by `tick.random("wear").for_entity(business)`, and the units are removed. | `wear` |
| 2. Close | businesses with money below `close_below` | money, `good` and any `labour` go to the owner, and `capital` to the recipient; then the business ends | `close` |
| 3. Pay | each business | money above `keep_per_hour` × tomorrow's hiring goes to the owner | `pay` |
| 4. Found | households with at least `stake` money, with chance `founding` / 100,000, drawn by `tick.random("found").for_entity(household).between(0, 99_999)` | a new business with its type's default values, `owner` this household, and `stake` money moved from the household | `found` |

- Each wear, close, payment and founding is one transaction, whose source is the business, or the founding household.
- **The owner** is the business's `owner`, if it is an active entity of the `owner` type. Otherwise everything goes to the recipient, such as the state.
- Tomorrow's hiring is what Plan would set now.

**Installing.** It refuses, saying why, if:
- a type, property, resource or period is missing or has the wrong form, or two of the types or resources named are the same;
- `capital` is not storable, transformable and transferable;
- there is not exactly one active entity of type `recipient`.

### 5. The guide

`docs/creating-worlds.md` gains a section on `business`, with an example run by `cargo test`. The example should show a stalled village restarting. The guide says:
- `hours_per_capital` must match `recipe`'s `labour_per_batch` and what one unit of capital should allow;
- growth needs labour to spare, so a world should start with capacity below the hours on offer;
- `stake` should be near what a household typically holds, or nobody founds;
- `keep_per_hour` should be about the wage, and at least 1;
- a new business starts with its type's default values, so a world with `adjusting_prices` should give `price` a sensible default;
- a business that `population` leaves without an owner pays the recipient.

## What the village shows

Each was measured first in a throwaway model, over 100 seeds, with these parameters: `stake` 750, `founding` 2,000, `keep_per_hour` 75, `close_below` 1, `invest` 25, `wear` 100, `hours_per_capital` 8, `labour_per_capital` 40, `every` day. The starting bakery has capital 10 and the first household as its owner. A new business's `price` defaults to 150.

| Village, 5 years | In the throwaway model | Acceptance |
|---|---|---|
| Row 1 of ticket 14 (each eats 5, wage 75, price 150, bakery 6000, changes 5), with `business` | every seed had a founding, a growth, a shrink and a closing; about 27 foundings and 27 closings a run | all four in each of seeds 1 to 5 |
| Ticket 14's village with each eating 4, which stops for good without `business` in 95 of 100 seeds | with `business`, production is running in the last 30 days in 93 of those 95 | in at least 9 of seeds 1 to 10 that stop without it |
| `money_village()` with `business`, `invest` 0, `wear` 0, `founding` 0, `keep_per_hour` at least 1 and capacity above any hiring | matched without `business` every day of a year, in money, stocks, `wanted` and `unmet` | the same for seeds 1 to 3, events aside |

With a `stake` above what any household holds, nobody founds again: at 2,000, 6 of 58 stalled seeds stayed dead, against 2 of 95 at 750. With `keep_per_hour` 0, Pay sweeps every day's takings to the owner.

## Interface

`catalogue()` also returns `business`. `posted_prices` and `adjusting_prices` gain the optional `hiring` parameter. Nothing else public changes.

## Design limits

- `econlab-kernel`, `econlab-model`, `village()`, `money_village()` and the other modules' behaviour do not change, except for the optional `hiring` cap. If one must, stop and ask the user.
- The module keeps its state in the world (ADR 0005), so saves need no change. Whole numbers only.
- A run's cost grows no faster than the number of entities times its logarithm.

## Out of scope

Debts, loans and bankruptcy (Phase 3); several owners or shares; selling a business; buying capital from another producer; choosing prices from costs; several goods.

## Known limits

- A business can still spend more on wages than it earns. It then runs out of money and closes. This is an outcome, not an error (SRS 16.4).
- `population` does not pass businesses to heirs. A business whose owner's household has closed pays the recipient.
- Capital is made only from labour, by the business itself.
- A business decides once a day, from its unsold goods only.
- Wear is the only cause of shrinking capital.
- Most new businesses close soon: a new one spends its stake on building capital. In the throwaway model, about as many closed as were founded.
- Profits go to the owner, so one household can end up holding much of the money. Founding needs a household with at least `stake`.
- Money paid to the recipient leaves circulation, since nothing spends it yet.

## Acceptance criteria

- [x] With `hiring` null, `posted_prices` and `adjusting_prices` match ticket 14's results exactly. With it set, no producer hires more hours than its `hiring`.
- [x] Every row of Scope 3's example gives the result shown.
- [x] Each step of Scope 4 behaves as described, each in its own transaction with the event kind shown. Each wear and founding draw gives the result of its rule.
- [x] Over a year, the capital worn out among 10,000 units is within 4 standard deviations of `wear` / 100,000 of them.
- [x] Every row of *What the village shows* holds.
- [x] The totals of money never change except as `fixed_money` or `issued_money` allows. No capital or good appears except by a transformation.
- [x] A closed business holds nothing, and its owner or the recipient received what it had.
- [x] Inactive entities take no part. With no businesses or households, the day still completes.
- [x] It works with `population`: a 20-year run with births, deaths, `issued_money`, `adjusting_prices` and `business` completes without errors, and money paid to the recipient is accounted for.
- [x] Amounts near the `i64` limit work, and passing it stops the simulation with an error, not a panic.
- [x] Each reason to refuse returns `ManifestError::Install` with a message naming the cause.
- [x] A run saved and loaded midway matches an uninterrupted one on every later day, events included, with a founding and a closing before and after.
- [x] Two runs with the same seed are identical, and another seed differs.
- [x] `econlab-kernel` is unchanged, and all of tickets 02 to 15's behaviours still hold.
- [x] The guide's new example runs in `cargo test`.
- [x] `npm run check` passes.

## Progress

- [x] 1. the labour market's optional `hiring` cap
- [x] 2. `business` in the catalogue; Plan sets `hiring`
- [x] 3. Build turns hours above capacity into capital
- [x] 4. Run, step 1: Wear
- [x] 5. Run, step 2: Close
- [x] 6. Run, step 3: Pay
- [x] 7. Run, step 4: Found
- [x] 8. refusals
- [x] acceptance tests: villages, wear's spread, conservation, edges, limits, population, saves, determinism
- [x] 9. a closed business's capital goes to the recipient
- [x] 10. the guide
- [x] review: run cost, guide fixes, gap tests; VERIFY's hang at near-i64 capital with partial wear is the known limit the user accepted with the wear ruling
- Ruling (not in the ticket, by the user): Wear draws `between(0, 99_999)` once per unit of capital, in order, from the business's `wear` stream; a unit wears if its draw is below `wear`. No draws when `wear` is 0 or 100,000. Cost grows with the capital held: a known limit.
- Ruling (not in the ticket): installing also refuses a producer whose `money` default is not 0, since a founding would otherwise create money.
- Ruling (by the user): Close sends capital to the recipient, not the owner. Otherwise a household holding capital cannot be closed by `population`, which passes on only money and its good.
- Ruling (by the user): capacity caps hiring, not production: hours above capacity short of a whole unit of capital are left for `recipe`. Documented in the guide.

**Master, 2026-12-20:** The boxes had never been ticked. `qa` checked all 16 in VERIFY mode, and each has a passing test (`hiring.rs`, `business.rs`, `business_run.rs`, `business_edges.rs`, `business_village.rs`, `business_world.rs`, `business_installing.rs`). The Master confirmed the two it left open. 14: the ticket 16 merge (6f0f042) changes nothing in `crates/kernel`. 15: the guide's `business` section has the stalled-village example, and `cargo test --doc` passes. `npm run check` passes.
