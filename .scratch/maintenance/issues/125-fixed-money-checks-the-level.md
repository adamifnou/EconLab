# 125: `fixed_money` checks the supply level, not only its changes

**Status:** needs-info (questions answered; ready-for-agent once the user approves the criteria and seams)
**Level:** Standard
**Blocked by:** none
**SRS:** 6.2, 16.1, 18.3; ADR 0015 (outside money)
**Test seams:**
- a new `crates/mechanisms/tests/fixed_money_level.rs`, through `catalogue()`, `Model::save`, `load` and `branch`, and `common::accounting::resealed`
- the existing `checkpoints.rs` and `money.rs`, unchanged
- `crates/experiment/tests/branch.rs`, unchanged
- `check:fingerprint` and `check:lengnick`

**Test command:** `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-mechanisms --test fixed_money_level`; before merge, `npm run check`.

## Goal

An edited checkpoint holding more money than the fixed supply is refused, naming `money`. Today `fixed_money` checks only changes, and the `accounting` money row is exempt under it. From 44's review (Master, 2027-01-01); kept out of 109 by the user (2027-01-01).

- `fixed_money` keeps the total it finds at install. Each tick, a process in the manifest's last phase compares the money held by living holders with that total; if they differ, the step stops, naming the property.
- No new parameter, so pinned manifest hashes do not move.
- Loading and branching build the day-0 world from the checkpoint's own seed, so the total at install is the true one.

Why the seed matters (economist): `Model::branch` sets `manifest.seed`, then `create_initial(.., manifest.seed)` (`crates/model/src/model.rs:80`). Household money drawn between 0 and 100 might total 4,913 under seed 1 and 5,102 under seed 2, so a total taken at install would refuse every honest branch.

## Scope

**Builds:** the `fixed_money/level` process (one pass, i128, checked); in `econlab-model` only, `resume` draws the initial entities with the saved manifest's seed and the run continues under the branch seed (kernel unchanged); the module description and docs.

**Left out:** `issued_money` without `accounting` has the same blind spot, but its totals are stored in the world, so an edit changing both sides cannot be detected anyway.

## Acceptance criteria

- [ ] **Level held.** A, B and C hold 100 each (supply 300). A pays B 30; the check passes every tick at 300.
- [ ] **Edited checkpoint refused.** Saved at tick 5, C edited to 101 and resealed: the first step after loading stops with "the total of money is 301, not the fixed supply 300". C edited to 99 (299) is also refused. An unedited checkpoint round-trips and matches an uninterrupted run.
- [ ] **An honest branch is accepted.** Household money drawn between 0 and 100 (T1 under seed 1). Saved at tick 5 and branched under seed 2, whose own day-0 draw would total T2 ≠ T1, the run goes on without refusal; its rows equal today's branch output.
- [ ] **Branch outputs unchanged.** The existing `branch.rs` and Lengnick `p7c` fixtures give identical output.
- [ ] **AC-13.** `check:fingerprint`, AC-01 and the pinned manifest hashes unchanged byte for byte. Only `Model::processes()` gains `fixed_money/level`.
- [ ] **Cost.** One pass over living holders per tick; `check:lengnick` wall time within ±3% noise, on one commit.
- [ ] **Kernel unchanged.** `git diff develop...HEAD -- crates/kernel` is empty.
- [ ] The user approves the criteria and seams.

## Decisions

1. **Economist triage on the user's delegation (2027-01-01).**
2. **The user (2027-01-01):** on load and branch, day 0 is drawn with the checkpoint's own seed; the run continues under the branch seed.
3. **The user (2027-01-01):** the level check runs every tick, in the last phase.
