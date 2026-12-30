# 72: The runner checks the experiment's `events` list

**Status:** resolved
**Level:** Standard (the economist said Light, 2026-12-27; raised by the Master, 2026-12-29: refusing an entry is a behaviour change, so it needs a failing test first)
**Blocked by:** none
**Test seams:** `Experiment::validate` in `crates/experiment/tests/experiment_file.rs`
**Test command:** `cargo test`
**SRS:** 16.5, 16.4

## Goal

Raised in the review of ticket 53 (2026-12-21). An experiment's top-level `events` list ("event kinds whose records go into the output", `crates/experiment/src/experiment.rs`) is matched as text. A misspelt entry such as `"events": ["consme"]` is accepted and logs nothing. Ticket 53 fixed the same fault for flows: `Experiment::validate` now knows every scenario's `Model::event_kinds()`, so refusing an unknown entry there is a small extension.

Also noted (minor): `declared_by` in `crates/mechanisms/tests/event_kinds.rs` measures a module's kinds as a difference between manifests, so a kind two modules of one fixture share would not show. No fixture pairs such modules today.

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Light, no economic content, no blockers. Criteria: an unknown `events` entry is refused, naming it; known kinds and `[]` pass (the Lengnick files use `[]`). Seam: `Experiment::validate`, tested in `crates/experiment/tests/experiment_file.rs`; command `cargo test -p econlab-experiment --test experiment_file`. The `declared_by` note: wontfix until a fixture pairs two such modules.

## Progress

- 2026-12-30: an unknown `events` entry is refused with `ExperimentError::UnknownEventsEntry`, naming it and the known kinds; a known kind and `[]` pass.
