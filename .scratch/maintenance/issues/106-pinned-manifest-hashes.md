# 106: Committed experiment files keep their manifest hashes

**Status:** ready-for-agent
**Level:** Standard (protection tests only)
**Blocked by:** none
**Blocks:** 51
**SRS:** 17.1, 17.3
**Test seams:** `Experiment::from_text` and `Experiment::manifest_for` in `crates/experiment/tests/`
**Test command:** `cargo test`

## Goal

Ticket 51 changes how every scenario's manifest is built. Its criteria cover the new override shapes, not the files already committed. A test pins the hash of `manifest_for(scenario, seed)` for the docked and pre-registered files, so a silent change to their starting manifest fails.

## Acceptance criteria

- [x] Pinned hashes, each with the seed and scenario it covers: Lengnick `main/0`, `sens-S1/0` and `p6/0` (which use overrides), one `p8` sweep point, run L (`docs/patterns/L.json`) and `crates/experiment/tests/flagship-check.json`.
- [x] The test fails, naming the file, if any hash changes.
- [x] Updating a hash needs a stated reason in the commit, as `fingerprint.txt` does.

## Decisions

1. The economist and the developer, on the user's request (2026-12-29): a guard for ticket 51 while docking waits.

## Progress

- Pinned hashes for main/0, sens-S1/0, p6/0 (`drop`), p8/0 (`kappa=5`), L.json and flagship-check.json in `crates/experiment/tests/pinned_manifests.rs`; protection test, passes on current code, seen failing with a mutated hash (names file, scenario, seed). The failure message states the commit-reason rule. Review: no findings left.
