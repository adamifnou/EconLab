# Random numbers are calculated with SipHash, not taken from a sequence

A usual generator hands out one long list, so one extra draw shifts every later result. Here each random number is calculated with SipHash-2-4 from what it is for: the seed, process, stream name, tick, entity and how many were drawn before it. Runs with the same seed can then be compared fairly even after they diverge (SRS 17.2), processes stay stateless, and a checkpoint need only save the seed.

SipHash is small enough to write without a library (ADR 0001) and has published test values. Rust's built-in hasher was rejected because its algorithm may change between Rust versions.

The exact calculation is in ticket 06, Scope 4.

A whole number in a range is the draw scaled to the range, not a remainder. A remainder would scramble every result when a limit changes slightly, such as a wage cap from 100 to 101, so runs could not be compared.

## Consequences

- Changing the calculation in any way changes every random result, so old runs could no longer be reproduced.
- Renaming a process or a stream changes its numbers.
- Asking for the same stream twice in one process run repeats its numbers.
- Entity ids are issued in creation order. If two runs create entities differently, the same id can mean different entities, so their luck no longer matches.
- Adding one item to a shuffled list changes the whole order. A model that needs a stable order can sort by each entity's own random number instead.
- The numbers are not for security use.
