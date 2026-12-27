# 31: Need that varies by a percentage, keeping the average exact

**Status:** ready-for-agent
**Level:** Critical
**Deferred:** to Phase 5, or the first experiment ticket that needs a pure-risk sweep (economist on the user's delegation, 2026-12-18)
**Blocked by:** none
**SRS:** 2.2, 7.2, 7.4, 17.2, AC-05, AC-06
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

All whole numbers. The average is exactly `need`, because random rounding is unbiased. It can never go below 0 because `p ≤ 100`, so no floor is needed. Examples (exact): need 1, p 100 → 0..2, mean 1, variance 0.5025; need 3, p 33 → 2..4, mean 3, variance 0.4975. Need 0 never varies.

## Decisions (for when it is picked up)

Triage by the economist on the user's delegation (2026-12-18):

1. An optional parameter `relative_variation`, default 0, on `random_need`, keeping version 1: every existing manifest runs identically, and an older engine refuses the unknown parameter rather than silently differing. Setting both `variation` and `relative_variation` is refused.
2. It is per agent (ADR 0011).
3. Volatility proportional to need is acceptable if documented. Drawing per person and summing per household is a later change.

## Acceptance criteria

- [ ] With the relative setting, each day's need lies within `need·(100±p)/100` (rounded as above) and is never negative.
- [ ] Over 100,000 draws at need 1 and p 100, the mean is within 1 ± 0.007 (3 standard errors); with `variation` 3 at need 1 it is about 1.43.
- [ ] Setting both `variation` and `relative_variation` is refused, naming both.
- [ ] With p 0 it matches `subsistence` exactly.
- [ ] Same manifest and seed: identical runs; no draw depends on visiting order.
- [ ] Manifests using `variation` run exactly as before.
- [ ] Checked arithmetic throughout; refusals name the cause.
- [ ] The guide explains when to use which setting.

## Progress

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Standard, no blockers; keep the Deferred line. Hand checks hold (need 1, p 100: 0..2, mean 1, variance 0.5025; need 3, p 33: variance 0.4975; SE over 100k draws 0.00224, so ±0.007 is 3 SE; `variation` 3 mean 1.4286). Add: the mean is exact (E⌊(X+R)/100⌋ = X/100), shown by an exhaustive loop over R = 0..99 for a few X. Correct: "p 0 matches subsistence" must say p 0 makes no draw, or compare needs only. Test command: `CARGO_BUILD_JOBS=4 cargo test -p econlab-mechanisms --test random_need`.
