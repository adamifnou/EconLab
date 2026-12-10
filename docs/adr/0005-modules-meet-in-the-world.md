# Modules share data through the world and never call each other

A module leaves stock or a property in the world, and another module reads it later in the tick. No module holds a reference to another, or knows which one it works with. So one module can be replaced by editing the manifest alone (SRS 3.2), processes stay stateless, and a checkpoint needs to save nothing but the world, the tick and the seed.

Letting modules call each other through shared functions was rejected: every module that calls another would have to change whenever a replacement's function differs, and values passed between them would be invisible in the event record. Reversing this choice later would change every module.

## Consequences

- What modules agree on is the names, types and meanings of shared properties and resources, and the order of the phases. Interfaces (ticket 07) only state that some earlier module keeps that agreement.
- A module must check at install that the types, properties and resources it uses exist and have the right form, since the compiler cannot.
- Temporary values that modules exchange, such as how much a household wants today, are entity properties, so they are recorded in events and cost a little space.
- Two modules that must act on the same value in one tick depend on their phases, or their order in the manifest within a phase.
