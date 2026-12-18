# Agents differ through their own properties

Agents of one type can differ in two ways, and both live in ordinary entity properties.

1. **Starting values.** In a starting group, a whole-number property may be given as `{"Between": {"low": L, "high": H}}` instead of a single value. Each member gets its own whole number from `L` to `H`, both included, each equally likely, from `Random::between`. The stream is `Random::new(seed, "starting-groups")`, split with `Random::split` by the group's position in `initial` (from 0) and then by the member's position in its group (from 0). Within a member, ranged properties draw in the order the group lists them. The name has no `/`, so no module's setup stream (`<module id>/<stream>`) can equal it.
2. **Behaviour settings.** A module parameter may be declared *per agent* (`Parameter::per_agent`). Such a parameter accepts either a whole number, which means the same for every agent as before, or `{"String": "<property>"}`, which means each agent reads the setting from its own property of that name. The module says which entity type the property belongs to. At install the module checks that the property exists, is a required whole number, and that its declared minimum and maximum lie within the parameter's own, so every value it can hold is a valid setting.

Together these make heterogeneity a choice of the manifest: a group draws its members' settings from a range, and the modules read each member's own. A manifest that uses neither runs exactly as before.

Per-agent values as a list in the parameter was rejected: it ties a module setting to entity numbers and breaks when agents are born or die. A separate `<setting>_from` parameter per setting was rejected: it doubles every parameter and leaves two ways to say the same thing.

## Consequences

- The kernel learns nothing new. `Between` and `per_agent` live in `econlab-model`; draws use the kernel's existing `Random`.
- A setting the agent can change later, by a rule or a module, changes its behaviour from then on, because it is read when used.
- An agent created during a run (a birth, a new firm) gets the property's default or what its creating module sets, not a draw. Drawing for newcomers needs its own decision.
- Any module can make more of its parameters per agent later without changing the manifest format. Only whole-number parameters are covered for now.
- Only the uniform distribution exists. Others would be new variants beside `Between`.
