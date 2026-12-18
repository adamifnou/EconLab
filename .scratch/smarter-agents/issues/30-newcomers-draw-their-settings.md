# 30: Agents created during a run draw their own settings

**Status:** needs-triage
**Level:** Critical (proposed: randomness, a new manifest form, and an ADR)
**Blocked by:** none
**SRS:** 7.1, 7.2, 7.5 (demographics), 15 (manifest), 17.2 (randomness), AC-06
**ADRs:** 0004, 0011, probably a new one
**Test seams:** to agree. Likely `Manifest::from_text` and `Model::start` in `crates/model/tests/`, and `population` and `business` through `step_days` in `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

Ticket 25 lets a starting group draw each member's values from a `Between` range. Agents created later do not draw: a household founded by `population` (`crates/mechanisms/src/population.rs:362`) or a bakery founded by `business` (`crates/mechanisms/src/business.rs:255`) gets each property's default. ADR 0011 records this and says drawing for newcomers "needs its own decision".

The economist's review of ticket 25 found the cost: over decades, as people and firms turn over, the drawn variety fades and agents drift back towards being copies (weakness W1 in `.scratch/smarter-agents/spec.md` returns). In `varied-village.json` the defaults sit at or near the range means, so the average holds but the spread shrinks.

## Open questions (to settle in triage, then in the ADR)

1. **Where do a newcomer's ranges come from?** Options: reuse the `Between` ranges of the starting group of that type; a new per-type section in the manifest ("newcomers of type X draw property P between L and H"); or ranges on the entity type's property declaration itself.
2. **Who draws?** The kernel when an entity is created (it must stay mechanism-free; a range on a property declaration is not economic), the model crate, or each creating module.
3. **Which stream?** The draw must not depend on visiting order, and must not shift other draws (ADR 0004). Keyed by the new entity's id is the natural choice.
4. **Inheritance?** Should a newcomer instead copy or perturb a parent's or founder's settings (imitation, from the spec's list of human-like behaviours)? That is a behaviour, not a draw, so probably a later ticket, but the form chosen here should leave room for it.

## Acceptance criteria (draft)

- [ ] A household founded during a run, and a bakery founded during a run, draw their settings from the declared ranges.
- [ ] Same manifest and seed: identical runs. A newcomer's draw does not depend on visiting order or on other draws.
- [ ] A manifest that declares no ranges for newcomers runs exactly as before.
- [ ] After a long run of a varied village (several decades), the spread of each drawn setting has not collapsed towards the default.
- [ ] Refusals name the cause for a bad range.
- [ ] The kernel learns nothing about households or firms (SRS 3.2).
- [ ] The economist reviewer passes the ADR.

## Progress
