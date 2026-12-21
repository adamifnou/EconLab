# 54: Processes run at the start or the end of a period

**Status:** resolved
**Level:** Standard (raise to Critical if the kernel must change)
**Blocked by:** none
**SRS:** 12.1, 12.2
**Test seams:** a module with `every` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's month is: firm and household decisions, then 21 days of trade and production, then wages and profits (protocol A10). The kernel already supports this, since a `Process` has an `offset` and fires when `tick % length == offset` (`crates/kernel/src/simulation.rs`). But every module hard-codes `offset: 0` (`crates/mechanisms/src/lib.rs`, `business.rs`, `issued_money.rs`, `population.rs`, `crates/model/src/rules.rs`). So a monthly process runs on day 21 in its phase. Start-of-month decisions would then run inside the last day, before that day's trade.

Add an optional parameter `at`, either `start` (first tick of the period, offset 1) or `end` (last tick, offset 0, the default), to every module that takes `every`. Read it through one shared helper. A one-tick period ignores it.

This is the protocol's prerequisite for ticket 39 (item 13).

## Acceptance criteria

- [x] With a 21-tick month, `at: start` runs on ticks 1, 22, 43 and `at: end` on ticks 21, 42, 63.
- [x] With `at` omitted, every existing fixture is unchanged.
- [x] An unknown `at` value is refused, naming the value.
- [x] The description of each affected module mentions `at`.
- [x] Checkpoint on tick 10, then resume, matches an uninterrupted run.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 13 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. `at` defaults to null, which means `end`, and `Model::save` leaves out null parameters. A default of `end` would have been written into every save and changed `village.final`. This adds `Model::save` / `Model::load` as a seam.
4. The declarative rules (`crates/model/src/rules.rs`) keep `offset: 0`: they take no `every` and always run each tick.

## Progress

- `Model::save` leaves out null parameters, so adding the optional `at` (null means `end`) keeps `village.final` byte-identical. Load fills them back in.
- `issued_money` with a 21-tick month runs on ticks 1, 22, 43 at `start` and 21, 42, 63 at `end` or by default, through the shared `period_offset`. The generated `docs/models/` files list `at`.
- `business/run` takes `at` the same way; `build` and `plan` stay daily.
- `population/life` takes `at` the same way.
- An `at` other than `start` or `end` is refused at install, naming the value.
- A one-tick period ignores `at`.
- The three descriptions, the guide and `docs/models/` explain `at`.
- A run saved on tick 10 and loaded matches an uninterrupted run to tick 63, for all three modules, at `start` and by default (passed at once; kept as protection).

## Review

No blocking findings. Two minor ones:

- The guide did not say what the first `population` run does at `start`: a sentence was added.
- The editor marks a field when its parameter's name is a word in the refusal, and `at` is an ordinary word (`ui/src/lib/refusal.ts`), so some unrelated refusals mark it too. Left as a follow-up: the refusal text itself is right.
