# Newcomers draw ranged defaults

ADR 0011 lets the members of a starting group draw their values from a range. This ADR extends that to agents created during a run, such as a household founded by `population` or a bakery founded by `business`. Their spread belongs to the entity type, so it is declared there.

1. **Ranges go on the type's property.** A property's `default` may be `{"Between": {"low": L, "high": H}}`, the same form a starting group uses. A fixed default is written exactly as before.
2. **The kernel draws when it creates the entity.** When an entity is created and the property is not given, the kernel draws a whole number from `L` to `H`, both included, each equally likely. The stream is `Random::new(seed, "defaults")`, then `for_entity(id)`, then `split` by the property's position in its type (from 0), then one `between(L, H)`. The world's own seed, from `World::with_seed`, is used, and `Model::start` gives it the manifest's seed. The name has no `/`, so no module's setup stream can equal it, and it differs from `"starting-groups"`. A draw depends only on the seed, the entity's id and the property, so other draws never shift it. Ids follow creation order, as ADR 0004 says.
3. **An explicit value always wins.** That includes a starting member's plain value or its own `Between`, and a value the creating module sets, such as `population`'s `need`.
4. **Registration refuses bad ranges,** naming the type and the property: low above high, a range outside the property's minimum or maximum, and a range on a property that is not a whole number.

Drawing in the kernel, and not in each module, is because a drawn default is a typed-property feature (SRS 4.3), not a mechanism. Drawing in every module would duplicate the code and let modules disagree. Drawing in a later process was rejected too, because newcomers would sit on the plain default for part of a tick.

Ranges on starting groups only was rejected. The spread belongs to the type, and several groups of one type may need to differ.

## Consequences

- The kernel learns nothing about households or firms. It only knows that a default may be a range. `check:kernel-deps` still passes.
- Fresh uniform draws keep the distribution of each trait among newcomers stationary, by construction. Variety does not fade as people and firms turn over.
- Inheritance, where a parent's value passes to a child, comes later as an imitation behaviour. It sets the value explicitly, since an explicit value wins. Only then can selection on traits act across generations.
- Selection by survival can still tilt the mix of living agents, because agents with some values may last longer. That tilt comes from the agents' own choices and is not an imposed pattern.
- A manifest with only fixed defaults runs exactly as before.
