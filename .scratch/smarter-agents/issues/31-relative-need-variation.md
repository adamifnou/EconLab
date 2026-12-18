# 31: Need that varies by a percentage, keeping the average exact

**Status:** needs-triage
**Level:** Critical (proposed: randomness)
**Blocked by:** none
**SRS:** 2.2, 7.2 (randomized behaviour), 7.4, 17.2 (randomness)
**ADRs:** 0003, 0004, 0011
**Test seams:** the modules through `step_days` in `crates/mechanisms/tests/`, as in `random_need.rs`; reproducibility by running the same manifest twice and with another seed.
**Test command:** `cargo test`

## Goal

`random_need` (ticket 25) draws a day's need as `need` ± up to `variation`, floored at 0. When `variation` is larger than `need`, the floor raises average need (need 1, variation 3 averages about 1.43), so a sweep over `variation` mixes "more risk" with "more demand". The guide now warns about this.

For experiments that need pure risk, where turning variation up changes the spread but never the average, the economist proposed a relative variation as a separate, opt-in setting. Source: `docs/research/2026-12-18-econlab-assessment.md`, appendix, option C and recommendation 4. The current `variation` behaviour stays as it is.

## The idea (from the economist)

A whole-number percentage `p` from 0 to 100:

1. Draw X uniformly from `need·(100−p)` to `need·(100+p)`.
2. Draw R uniformly from 0 to 99.
3. Today's need is `⌊(X + R) / 100⌋`.

All whole numbers. The average is exactly `need`, because random rounding is unbiased. It can never go below 0 because `p ≤ 100`, so no floor is needed. Examples: need 1, p 100 → 0..2, mean 1, variance 0.5; need 3, p 33 → 2..4, mean 3, variance 0.5.

## Open questions (to settle in triage)

1. **Shape:** a new parameter on `random_need` (for example `relative_variation`, used instead of `variation`, the two refused together), or a new module version, or a new module?
2. **Per agent:** should `p` be a per-agent setting like `variation` (ADR 0011)? Probably yes.
3. **The assumption it adds:** volatility proportional to need, so a household of 6 swings 6 times as much as a single (independent shocks per person would give about √6). Is that acceptable, documented, for now? The alternative (draw per person and sum per household) needs `population`'s data and is a larger change.

## Acceptance criteria (draft)

- [ ] With the relative setting, each day's need lies within `need·(100±p)/100` (rounded as above) and is never negative.
- [ ] Over many draws, the average equals `need` within sampling error, and a test shows it does so where the current `variation` would not (need 1, spread as large as need 3).
- [ ] With p 0 it matches `subsistence` exactly.
- [ ] Same manifest and seed: identical runs; no draw depends on visiting order.
- [ ] Manifests using `variation` run exactly as before.
- [ ] Checked arithmetic throughout; refusals name the cause.
- [ ] The guide explains when to use which setting.

## Progress
