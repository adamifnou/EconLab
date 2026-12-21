# 54: Processes run at the start or the end of a period

**Status:** ready-for-agent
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

- [ ] With a 21-tick month, `at: start` runs on ticks 1, 22, 43 and `at: end` on ticks 21, 42, 63.
- [ ] With `at` omitted, every existing fixture is unchanged.
- [ ] An unknown `at` value is refused, naming the value.
- [ ] The description of each affected module mentions `at`.
- [ ] Checkpoint on tick 10, then resume, matches an uninterrupted run.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 13 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

## Progress

- `Model::save` leaves out null parameters, so adding the optional `at` (null means `end`) keeps `village.final` byte-identical. Load fills them back in.
- `issued_money` with a 21-tick month runs on ticks 1, 22, 43 at `start` and 21, 42, 63 at `end` or by default, through the shared `period_offset`. The generated `docs/models/` files list `at`.
- `business/run` takes `at` the same way; `build` and `plan` stay daily.
- `population/life` takes `at` the same way.
- An `at` other than `start` or `end` is refused at install, naming the value.
- A one-tick period ignores `at`.
- The three descriptions, the guide and `docs/models/` explain `at`.
- A run saved on tick 10 and loaded matches an uninterrupted run to tick 63, for all three modules, at `start` and by default (passed at once; kept as protection).
