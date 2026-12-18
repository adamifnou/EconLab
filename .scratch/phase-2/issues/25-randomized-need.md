# 25: Households and firms that differ, and needs that vary

**Status:** resolved
**Level:** Critical
**Blocked by:** 23 (both change starting-group values; build on it, not beside it)
**SRS:** 7.1, 7.2 (type 6, randomized behaviour), 7.4, 13 (randomness), 22 (Phase 2, "additional agent behaviors"), AC-04, AC-06
**ADRs:** 0003, 0004, 0005, new 0011
**Test seams:** `Manifest::from_text` and `Model::start` in `crates/model/tests/`; the modules through `step_days` in `crates/mechanisms/tests/`; reproducibility by running the same manifest twice and with another seed.
**Test command:** `cargo test`

## Goal

Agents of the same type stop being copies of each other. Each household and each firm can start with its own values and its own behaviour settings, drawn once from ranges. Households' daily need can also vary at random. This meets AC-06 and answers the first weakness in `.scratch/smarter-agents/spec.md`.

## Why now

The economist's review (2026-12-13) found that every household in `growth-village.json` starts identical and follows one rule with one set of numbers, and so does every bakery. They differ only by luck. A model of identical agents can't show what agent-based modelling is for: how different people and firms, acting on their own, produce the aggregate. The fix belongs at the foundation, before Phase 3 builds on it.

## The idea

Three parts, each deterministic from the seed.

### 1. Drawn starting values

In a starting group, a whole-number property can be given as a range instead of a single value: `between low and high`. Each member gets its own draw, uniform and inclusive, from the kernel's `Random`. The stream is named for the starting groups and split per group and member, so a draw doesn't depend on the order of other groups.

### 2. Behaviour settings per agent

Some module parameters describe how an agent behaves, not the world. In this ticket those settings can come from each agent's own property instead of one number for everyone:

| Module | Setting | Per agent means |
|---|---|---|
| `subsistence` | `reserve` | each household keeps its own buffer |
| `adjusting_prices` | `price_change` | each producer moves its price by its own step |
| `adjusting_prices` | `wage_change` | each household moves its wage by its own step |

ADR 0011 records how a manifest says "read it from this property" while a plain number keeps meaning "the same for all". Today's manifests must keep running unchanged.

### 3. Needs that vary from day to day

A new module, `random_need`, version 1. It provides `household_demand` version 2, like `subsistence`, so the allocation modules work with either. It does what `subsistence` does, except that each day each household's need for that day is its `need` plus a draw between `-variation` and `+variation` (never below 0). `variation` is a whole number or a per-household property, as in part 2. The `need` property itself is not changed, so `population` stays its owner.

## Design limits

- Whole numbers only; draws use `Random::between`; checked arithmetic.
- Same manifest and seed: identical runs. No draw depends on the order entities are visited.
- No new resource or money is created by any of this. The daily physical and financial checks still pass.
- The kernel learns nothing about households or prices (SRS 3.2).

## Out of scope

- Distributions other than uniform.
- Per-agent settings for other modules (for example business founding). The ADR's form must allow adding them later.
- Search, information limits and expectations: later tickets in `.scratch/smarter-agents/spec.md`.

## Acceptance criteria

- [x] A group of 1,000 households with `reserve` between 0 and 6 gets values across the whole range. The same seed gives the same values, another seed different ones.
- [x] With per-agent `reserve`, `price_change` and `wage_change`, two agents in the same situation act differently according to their own settings.
- [x] A manifest where every setting is a plain number runs exactly as before (every summary equal for `first-village.json` and `growth-village.json`).
- [x] `random_need`: each day's need lies within `need ± variation` and is never negative. It runs in place of `subsistence` with each allocation module. With variation 0 it matches `subsistence` exactly.
- [x] Refusals name the cause: a range with low above high, a per-agent setting naming a missing or non-integer property.
- [x] A 1-year run of a varied `growth-village` passes the physical and financial checks every day.
- [x] ADR 0011 exists. The economist reviewer passes it. `npm run check` passes.

## Decisions

1. Randomized behaviour, uniform between two whole numbers (user, 2026-12-13).
2. Widened to per-agent starting values and behaviour settings, to address the economist's finding that agents are identical (user, 2026-12-13).

## Progress

Design: ADR 0011. `random_need` writes the day's need to a household property `need_today` (owned by it), which its eat step uses.

Behaviours, in order:

1. Pin growth-village's summary as it is now (protection for "runs exactly as before").
2. `Between` in a starting group: 1,000 members get values across the whole range; reads and writes through manifest text.
3. Same seed same draws, another seed different; a later group's draws don't change when an earlier group grows.
4. Refusals: `Between` with low above high, or on a property that isn't a whole number.
5. `Parameter::per_agent`: such a parameter accepts a property name; others still refuse text.
6. `subsistence` `reserve` per household.
7. `adjusting_prices` `price_change` per producer.
8. `adjusting_prices` `wage_change` per household.
9. Refusals: per-agent setting naming a missing, non-integer or out-of-range property.
10. `random_need`: each day's need within `need ± variation`, never negative; reproducible.
11. `random_need` with variation 0 equals `subsistence` with each allocation module.
12. `random_need` `variation` per household.
13. `examples/varied-village.json`: a varied growth-village passing the daily checks for a year.
- [x] 2. Between ranges in starting groups (a later refactor replaces the id shortcut with Random::split).
- [x] 3. Between draws follow the seed and ignore earlier groups' sizes.
- [x] 4. Refusals for low above high and non-integer properties.
- [x] 5. Parameter::per_agent accepts a property name.
- [x] 6. subsistence reserve per household.
- [x] 7. adjusting_prices price_change per producer.
- [x] 8. adjusting_prices wage_change per household.
- [x] 9. Per-agent settings with a missing, non-integer or too-wide property are refused at install.
- [x] 10. random_need draws need_today within need ± variation, keyed per household.
- [x] 11. random_need with variation 0 equals subsistence under each allocation; demand uses today's draw.
- [x] 12. random_need variation per household.
- [x] 13. examples/varied-village.json runs a year with daily checks and agents that differ.
- Review: reviewer and economist passed (ADR 0011 PASS); fixes in a refactor; fresh qa verified, two protection tests added.
