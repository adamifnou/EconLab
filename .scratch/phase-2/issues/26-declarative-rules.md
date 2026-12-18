# 26: Basic declarative rules

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none
**SRS:** 11.1 to 11.4, 11.6, 23.3, 3.2, 5.1, 22 (Phase 2, "basic declarative rules"), AC-04, AC-09, AC-10
**ADRs:** 0005, 0006, 0007, new 0010
**Test seams:** `Manifest::from_text`, `Model::start` and `step_days` in `crates/model/tests/`; `Setup::guard` through `fixed_money` and `issued_money` in `crates/mechanisms/tests/`; the editor's manifest-text functions in Vitest; open and save byte equality in Playwright; that the kernel depends on no mechanism, through `npm run check:kernel-deps`.
**Test command:** `cargo test`, then `npm run test:ui`, then `npm run test:browser`

## Goal

A manifest can hold rules that change entity properties without a new module: "each day, in the planning phase, for every household whose `hours` is below 4, set `hours` to 4". This meets AC-09.

## Why now

SRS 22 lists basic declarative rules for Phase 2, and AC-09 asks that a rule reads state, proposes a change, passes validation and commits without changing state while it is evaluated.

## The idea

A new top-level manifest section, `rules`, a list (ADR 0010 records why it is not a module: modules appear once per manifest, and rules are many and structured). Each rule follows SRS 11.2, kept basic:

| Field | Meaning |
|---|---|
| id | unique, persistent |
| name, description | text |
| active | yes or no |
| phase | one of the model's phases |
| priority | whole number |
| policy | how conflicts resolve; only `priority` for now |
| entity_type | the entities it looks at |
| when | one condition: an integer property compared (`<`, `<=`, `=`, `>=`, `>`, `!=`) with a whole number |
| then | one action on an integer property of the same entity: `set`, `add`, `at_least` or `at_most` a whole number |

A rule's constraints (SRS 11.2) are its property's declared minimum and maximum, checked at commit.

Execution follows SRS 11.3, once per tick in the rule's phase, after that phase's module processes:

1. **Evaluate:** every active rule of the phase reads the same state, for living (active) entities only.
2. **Propose:** each matching entity yields a proposal (rule, entity, property, new value).
3. **Resolve:** when proposals hit the same property of the same entity, the higher priority wins; equal priorities go to the earlier rule in the list.
4. **Commit:** the winners are applied in one transaction, which validates them like any other change.

## Design limits

- Rules may not touch guarded properties, immutable properties or resources. A module marks the properties it guards at install with `Setup::guard(type, property)`; `fixed_money` and `issued_money` guard their money property. The model layer never names "money" itself (SRS 3.2). `Model::start` refuses a rule on a guarded property, naming the rule.
- Whole numbers, checked arithmetic. An overflow, or a result outside the property's declared bounds, fails the step and names the rule, entity and property. Nothing from that tick's rules is committed. A silent clamp would be an unstated assumption (SRS 2.2).
- No cascading (SRS 23.3): rules run in one pass per tick. A change a rule commits is first seen by rules on the next tick.
- A rule reads only its own entity's properties, so it cannot aim at an aggregate ("Emergence, not imposition", `.scratch/smarter-agents/spec.md`). Rules may write properties a module also writes, such as `need_today`; ADR 0010 states the order this produces.
- The kernel stays mechanism-free (SRS 3.2): rules are installed by the model layer as an ordinary process.

## Out of scope

- Several conditions, AND/OR, fuzzy rules (Phase 4), actions on resources or money, conflict policies other than priority (the `policy` field leaves room for min, max, add and weighted in Phase 4 without a format change).
- An editor for rules. The editor opens and saves a file with rules unchanged.

## Acceptance criteria

- [ ] A rule raises `hours` below 4 to 4 in its phase, only for matching living entities; all others are unchanged.
- [ ] Two rules on the same property: the higher priority wins; a tie goes to the earlier rule in the list; the result does not depend on the order entities are visited.
- [ ] Evaluation reads one snapshot: a second rule sees the values from before the first rule's proposal, and a committed rule change is first seen by rules of the same phase on the next tick, and by rules of later phases the same tick.
- [ ] Rules of a phase run after that phase's module processes; ADR 0010 states it and a test shows it.
- [ ] An inactive rule does nothing.
- [ ] An overflowing `add` in any matching rule, winner or not, or a winning result outside the property's declared min or max, fails the step with a message naming the rule, entity and property; nothing from that phase's rules is committed, earlier phases' commits stay, and the run stops.
- [ ] Refusals at start, each naming the rule: unknown entity type, property or phase; a guarded, immutable, optional or non-integer property; a duplicate id; an unknown policy.
- [ ] Checkpoint and resume with an active rule gives the same final state as an uninterrupted run.
- [ ] A manifest without `rules` loads and runs exactly as before (summaries equal for the three examples).
- [ ] Rules round-trip byte for byte through manifest files and the browser's open and save.
- [ ] `docs/creating-worlds.md` has a Rules section with a doctested example, and its "What isn't possible yet" is updated.
- [ ] ADR 0010 exists and the economist reviewer passes it. The kernel gains no rule or money concept (`check:kernel-deps`). `npm run check` passes.

## Decisions

1. Rules live in a new `rules` section of the manifest (user, 2026-12-13).
2. Triage by the economist on the user's delegation (2026-12-18): a `policy` field accepting only `priority`; constraints are the property's declared bounds, a violation fails the step; rules run after the phase's modules, in one pass, without cascading; living entities only; modules guard properties with `Setup::guard`, so the model layer never names money; rules read only their own entity.
3. The wording of the no-cascade, rule-vs-module write order, failed-step and overflow rules, and the optional-property refusal was corrected after review on 2026-12-18.

## Progress

- [x] 1. A `rules` section reads from and writes back to manifest text byte for byte; manifests without rules are unchanged.
- [x] 2. Active rules run once per tick in their phase, after its modules, on living entities of their type, committed in one transaction.
- [x] 3. Inactive rules do nothing; all comparisons and actions compute as specified.
- [x] 4. Conflicts on one property of one entity: higher priority wins, ties go to the earlier rule, independent of entity order.
- [x] 5. Rules read one snapshot and do not cascade; they run after their phase's modules (tests passed on arrival).
- [x] 6. An overflowing `add` in any matching rule, or a winner outside its bounds, fails the step naming rule, entity and property; nothing from that phase's rules commits, earlier phases' commits stay, and the run stops.
- [x] 7. `Model::start` refuses, naming the rule: unknown type, property or phase; immutable or non-integer property; duplicate id; unknown policy.
- [x] 8. Modules guard properties with `Setup::guard`; start refuses a rule that changes one, while reading it is allowed.
- [x] 9. `fixed_money` and `issued_money` guard their money property, so rules cannot change money.
- [x] 10. Review fix: `issued_money` also guards the issuer's `issued` and `destroyed` totals.
- [x] 11. Review fix: optional properties are refused at start; docs and criteria 3 and 6 reworded.
