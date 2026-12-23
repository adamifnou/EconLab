# 60: Branch continuations from a checkpoint under a new seed

**Status:** ready-for-agent
**Level:** Critical (randomness)
**Blocked by:** none
**SRS:** 17.1, 17.2, 17.3
**Test seams:** `crates/experiment` (runner) and `crates/model` checkpoint load
**Test command:** `cargo test`

## Goal

P7 (protocol §7.7, after Lengnick p.114) runs 20 histories. From a recession month and a boom month of each, it runs 125 continuations, each with and without a 5% money shock, on common random numbers. A checkpoint resumes under its own seed (`crates/model/src/checkpoint.rs`), so every continuation would repeat the same path. The protocol asks for this ticket if the engine cannot do it (§5 item 12).

- **Branch.** Load a checkpoint and continue under a new seed, `hash_text("<label>/<i>")` (ADR 0004). Draws before the branch tick are untouched. Draws after it come from the new seed.
- **Paired branches.** The runner can start two branches from one checkpoint with the same new seed, one with a scenario change applied at the branch tick, for example ticket 59's one-off issue. A scenario change may alter manifest parameters only. It is checked at load, and the difference is recorded.
- **Record.** The output records the parent checkpoint, the branch tick and the new seed.

## Acceptance criteria

- [ ] A branch under the checkpoint's own seed matches the uninterrupted run exactly.
- [ ] Two branches under different seeds match up to the branch tick and differ after it.
- [ ] The unchanged branch of a pair equals a plain branch under the same seed. The changed branch matches it up to the change tick.
- [ ] A change to anything but manifest parameters is refused.
- [ ] The same label and index give the same seed on any platform.
- [ ] The runner's output records parent, branch tick and seed.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 12 and §7.7 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

## Progress

- [x] 1. A branch under the checkpoint's own seed matches the uninterrupted run (`Model::branch`).
- [x] 2. Branches under different seeds are equal at the branch tick and differ after it (passed at once; kept, it fails if the seed is ignored).
- [x] 3. `Model::branch_changed` starts from a changed manifest, equals a plain branch until load, and returns its `ParameterChange`s.
- [x] 4. `branch_changed` refuses any difference but module parameter values (`LoadError::NotAParameterChange`).
- [x] 5. `branch_seed(label, i)` is `hash_text("label/i")`, pinned to a literal.
- [x] 6. `run_branches` runs every scenario from a checkpoint under each branch seed and records parent, branch tick, label, seeds and parameter changes.
- [x] Review: an unloadable checkpoint is refused naming the checkpoint; zero branches refused.
- [x] Review: a branched run's metadata lists the checkpoint's modules.
