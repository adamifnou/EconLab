# Rules are a section of the manifest, not a module

A rule is a short statement in the manifest: for entities of one type, when a property compares a certain way with a number, change a property. Rules are a top-level `rules` list beside `modules`. A module appears once per manifest, with settings; rules are many, each with its own structure, so a module with a list-valued setting was rejected. Reversing this later would change every manifest that has rules.

## Execution

- Once per tick, in the rule's `phase`, after every module process of that phase, in one pass. Nothing cascades within a phase: rules of the same phase first see a committed change next tick, while rules of later phases see it the same tick, as modules do.
- Evaluate: every rule reads the same snapshot, over living entities of its own type only. A rule reads only its own entity.
- Propose, then resolve per entity and property: the higher `priority` wins, a tie goes to the earlier rule in the list. `policy` accepts only `"priority"` for now, so `min`, `max`, `add` or `weighted` can be added later without changing the format.
- Commit all winners in one transaction.
- A rule may write a property a module also writes, such as `need_today`. A rule in the module's write phase or a later one decides what later phases see that tick. A rule in an earlier phase is overwritten by the module the same tick.

## Limits

- The constraints are the property's declared bounds. An `add` that overflows, in any matching rule whether it wins or not, or a winning value outside the bounds, fails the step naming the rule, entity and property. Nothing from that phase's rules is committed; commits of earlier phases stay, and the run is stopped: later steps return the same error, and it cannot be saved. Nothing is clamped.
- Start refuses a rule that cannot work: unknown type, property or phase, a property that is optional or not a whole number, or (for `then`) not mutable, a duplicate id, or another policy.
- A module reserves a property with `Setup::guard`. Start refuses a rule whose `then` changes it. `fixed_money` and `issued_money` guard their money property, and `issued_money` also guards its issuer's `issued` and `destroyed` totals, so rules may read money and its records but never change them. The model layer never names money, and the kernel learns no concept of a rule.

## Consequences

- Rules live in `econlab-model`, so a model without rules pays nothing and its manifest reads and writes as before.
- One condition and one action per rule, whole numbers only. Several conditions, resources and money need new fields later.
- Rules are data, so a UI can edit them and a manifest file can carry them.
- Rules cannot see other entities, so a rule such as "a household with a poor neighbour" needs a module.
