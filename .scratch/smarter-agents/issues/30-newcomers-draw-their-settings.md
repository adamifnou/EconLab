# 30: Agents created during a run draw their own settings

**Status:** resolved
**Level:** Critical (kernel and randomness)
**Blocked by:** none
**SRS:** 4.3, 7.1, 7.5, 8.5, 15.1, 17.2, 3.2, AC-05, AC-06, AC-10
**ADRs:** 0004, 0011, and a new ADR extending 0011
**Schedule:** after 36, before 42
**Test seams:** entity creation with a drawn default in `crates/kernel/tests/`; `Manifest::from_text` and `Model::start` in `crates/model/tests/`; `population` and `business` through `step_days` in `crates/mechanisms/tests/`; the editor round-trip in Vitest and Playwright; `check:kernel-deps`.
**Test command:** `cargo test`, then `npm run test:ui`, then `npm run test:browser`

## Goal

Ticket 25 lets a starting group draw each member's values from a `Between` range. Agents created later do not draw: a household founded by `population` (`crates/mechanisms/src/population.rs:362`) or a bakery founded by `business` (`crates/mechanisms/src/business.rs:255`) gets each property's default. ADR 0011 records this and says drawing for newcomers "needs its own decision".

The economist's review of ticket 25 found the cost: over decades, as people and firms turn over, the drawn variety fades and agents drift back towards being copies (weakness W1 in `.scratch/smarter-agents/spec.md` returns). In `varied-village.json` the defaults sit at or near the range means, so the average holds but the spread shrinks.

## Decisions

Triage by the economist on the user's delegation (2026-12-18):

1. **Ranges go on the entity type's property declaration:** `default` may be `Between`. A newcomer's spread belongs to the type, not to one starting group, and several groups of one type may declare different ranges.
2. **The kernel draws when it creates the entity.** A drawn default is a typed-property feature (SRS 4.3), not a mechanism. Drawing in every module would duplicate code and let modules disagree; drawing in a later process would leave newcomers on defaults for part of a tick.
3. **Stream:** `Random::new(seed, "defaults")`, then `for_entity(id)`, then `split(property position)`. Ids still depend on creation order, as ADR 0004 says.
4. **Inheritance comes later,** as an imitation behaviour: the creating module sets the value explicitly, and an explicit value always wins. The ADR must say that fresh uniform draws keep the trait distribution stationary by construction; selection (for example cautious households surviving) can only emerge once inheritance exists.

## Acceptance criteria

- [x] A property declaration may give its default as `Between {low, high}`; manifest files round-trip it, and the editor opens and saves it unchanged.
- [x] Households founded by `population` and bakeries founded by `business` during a run draw each such property from its range; a value the creating module sets explicitly wins (for example `population`'s `need`).
- [x] Starting-group members that omit the property draw it; members that set it keep their value.
- [x] Same manifest and seed give identical runs; a newcomer's draw depends only on its id and property (an extra draw elsewhere leaves it unchanged).
- [x] A manifest with only fixed defaults runs exactly as before (summaries equal for every example).
- [x] Refusals at start name the type and property: low above high, a range outside the property's min or max, a range on a non-integer property.
- [x] After 30 years of `varied-village` with ranged defaults, the mean and variance of each drawn setting among living agents lie within 99% sampling intervals of the declared uniform, computed in the test from n and the uniform's moments (for example, `reserve` 0..6 has variance 4.0).
- [x] Checkpoint and resume across a birth and a founding gives the same final state as an uninterrupted run.
- [x] The kernel learns nothing about households or firms (`check:kernel-deps`); the economist reviewer passes the ADR; `npm run check` passes.

## Progress
- Kernel: a property's default may be `Between`; an entity created without it draws from `Random::new(seed, "defaults").for_entity(id).split(position)`. `World::with_seed`; `Simulation::start` and `Model::start` set the seed.
- Kernel: registration refuses a ranged default with low above high, outside the bounds, or on a non-integer property, naming type and property. An explicit value wins.
- Newcomers from `population` and `business` draw ranged defaults (deterministic, checkpoint-safe). `varied-village.json` declares its settings as ranged defaults; after 30 years their mean and variance stay within 99% intervals of the declared uniform. Engine crates build at opt-level 3 in dev.
- Review: reviewer and economist passed (ADR 0012 approved); fixes: one seed per world, shared range reader, Bonferroni and exact variance in the 30-year check, editor round-trip tests. Follow-ups: `InvalidRange` does not say which rule broke; the editor shows a range as "[object Object]" (as for starting groups).
