# 23: Declare many entities at once when each points to a different one

**Status:** resolved
**Level:** Standard
**Blocked by:** none
**SRS:** 7.1, 17 (Model Manifest), 22 (Phase 2 exit criterion)
**ADRs:** 0007
**Test seams:** `Manifest::from_text` and `Model::start` in `crates/model/tests/`; the editor's manifest text functions in Vitest; the built page in Playwright (open and save keep the file's bytes).
**Test command:** `cargo test`, then `npm run test:ui`, then `npm run test:browser`

## Goal

A starting group can give each of its members a different reference, so 1,000 people living in 1,000 households are one group, not 1,000.

## Why now

The Phase 2 exit criterion asks that a user can open an example, change it and run it without writing code. Today `growth-village.json` holds 1,000 person groups and 10 bakery groups, because a group gives all its members the same values and each person's `home` must point to a different household. Making a village of a different size by hand is not realistic.

## The idea

A new value form, only for reference properties in starting groups: **spread**. It names the first entity and how many to cycle over. Member `i` of the group gets a reference to entity `first + (i mod over)`.

- 1,000 people over 1,000 households: one person per house.
- 2,000 people over 1,000 households: two per house.
- 10 bakeries over households 0 to 9: each has its own owner.

## Scope

1. The manifest reads and writes spread values in starting groups. The format stays 1: older files still read the same.
2. `Model::start` gives each member its reference in order. It refuses a spread whose range points outside the entities created before it, or at the wrong entity type, with a message naming the group.
3. `growth-village.json` is rewritten with spread values. Its run is identical to the old one, day by day.
4. The editor opens and saves a file with spread values without changing them. Editing a spread in the editor is out of scope.

## Design limits

- No randomness: the order is fixed.
- The kernel learns nothing new: spreading happens while the model is built.

## Out of scope

- Random assignment, and entities with no reference at all (people without a home).
- An editor control for spreads.

## Acceptance criteria

- [x] A group of 1,000 people spread over 1,000 households starts with person `i` in household `i`; 2,000 people give two per household.
- [x] A spread pointing past the last created entity, or at the wrong type, is refused with the group named.
- [x] The rewritten `growth-village.json` is far smaller and runs identically to the old one for 1 year (every summary equal).
- [x] Opening and saving the rewritten example in the browser gives the same bytes.
- [x] `npm run check` passes.

## Decisions

1. Spread in order, cycling, not random (user, 2026-12-13).
2. A spread is written `{"Spread": {"entity_type": …, "first": <entity id>, "over": …}}` in a group's `values`; the kernel is unchanged (Master, 2026-12-13).

## Progress
- [x] A spread value reads and writes back unchanged; plain values keep their shape and are refused when malformed. Existing tests adapted to `GroupValue` (types only).
- [x] `Model::start` gives member i a reference to entity first + (i mod over): 1,000 over 1,000 and 2,000 over 1,000 tested.
- [x] A spread with over 0, a range past the entities created before its group, or targets of another type is refused, naming the group; empty groups too.
- [x] `growth_village` builds one bakery and one person group with spreads; `growth-village.json` 311,361 → 16,987 bytes; 360 days equal to its long form, and its expansion equals the old file exactly.
- [x] A spread may range across an empty group of another type; a non-zero `first` is tested.
- [x] A spread on a property its type lacks, or on a non-reference property, is refused naming the group, empty groups too.
