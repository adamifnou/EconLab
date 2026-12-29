# 98: Lengnick checkpoint command line and p7c continuations

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 84
**Blocks:** 81
**SRS:** 17.3, 18.2
**Test seams:** `crates/experiment/tests/cli.rs` (checkpoint and branch commands), `crates/experiment/tests/lengnick.rs` (ticket 43's label test) and `tools/docking/lengnick/generate.ts` with its vitest (`p7c(tick)`)
**Test command:** `npm run check`

## Goal

Split from ticket 84 by the economist's re-triage, approved by the user (2026-12-29). Protocol §7.7 (P7) continues 125 runs from a `p7h` state, with and without a 5% helicopter drop. `econlab-experiment` takes only an experiment file: it cannot save a checkpoint at a tick, and no command line calls `run_branches`. This ticket adds both and the generator for the p7c continuations. Cost at 0.077 s a month (after ticket 90): 32k months of history, up to 32k for the checkpoint pass and 600k of continuations, about 664k months or 14.2 h on this Mac.

## Acceptance criteria

- [x] `econlab-experiment` can run one seed of an experiment file and save a checkpoint at each of one or more given month-end ticks in a single pass. A tick that is not a multiple of 21 is refused. Tested: loading a checkpoint and continuing under the same seed gives exactly the same rows as the run that never stopped.
- [x] `econlab-experiment` can run `run_branches` from a checkpoint, given a label and a count. It prints the same output as the library and exits 0. A bad checkpoint fails on stderr with nothing on stdout.
- [x] The generator exports `p7c(tick)` on `ic1-helicopter.json`: 60 months, `base` and `drop` {scale_ppm 50,000, once = tick + 1}, label `lengnick-2013/p7c`, 125 branches, so the seeds are `hash_text("lengnick-2013/p7c/<j>")` for j = 0…124. Tested at tick 21 × 1,061: the drop lands on absolute tick 22,282, a household holding 100·10⁹ gains 5,000,000,000 and `issued` rises by exactly the sum. The base branch is unchanged on that tick.
- [x] Ticket 43's label test covers `p7c` through the generator. These files are written at run time (ticket 81), because each tick depends on that history's E_t.

## Progress

- `checkpoint` command: one baseline pass under a seed, saves `<dir>/<tick>.checkpoint`; resuming 21 reaches 42 exactly.
- Refused ticks (0, off the 21 grid, beyond days); `branch` command prints `run_branches`, bad checkpoint fails on stderr.
- Generator `p7c(tick)`: 125 seeds, base and a 5% drop at tick + 1; p6 shares `issued` and `drop`.
- `generate.ts p7c <tick>` prints the file at run time; label test covers p7c and the drop on tick 22,282 (a non-trading `reserve` holds the 100·10⁹, since household balances move with trade).

## Comments
