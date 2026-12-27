# 89: P8c sweep over k never takes effect below 7

**Status:** needs-triage
**Level:** Critical (proposed by the economist)
**Blocked by:** none
**SRS:** 17.3
**Test seams:** `planned_shopping` through `crates/mechanisms/tests/planned_shopping.rs` (if `known` drops surplus links) or the generated starts through `crates/experiment/tests/lengnick.rs` (if each k gets its own start)
**Test command:** `npm run check`

## Goal

Found by the economist's audit (2026-12-27). The top-up of links in `crates/mechanisms/src/market.rs` (~line 270) only adds links while a household has fewer than `known`; it never removes extras. IC-1 gives every household 7 links, so the `p8` sweep `known` ∈ {3, 4, 5, 6} runs as k = 7 (`visits` also stays 7). The pre-registered P8c result ("k ≤ 4 fails to self-organise") cannot be tested. The experiment-file test only checks that the override is declared, so it did not catch this. k = 10 works, since it adds links.

## Acceptance criteria

- [ ] In a `p8` run with k = 3, every household has exactly 3 links to active sellers after the first tick, and visits at most 3 sellers a day; likewise for 4, 5 and 6. Tested by effect, not by declaration.
- [ ] The route is chosen at triage: `known` drops surplus links (which ones, drawn from which stream), or a generated start with k links for each k. Whether `visits` follows k (as in S9, k = n) is settled in the same triage.
- [ ] k = 7 (the base) and k = 10 runs are unchanged; the fingerprint of `main/0` is unchanged.

## Comments
