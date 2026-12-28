# 89: P8c sweep over k never takes effect below 7

**Status:** resolved
**Level:** Critical (adds draws)
**Blocked by:** none
**SRS:** 17.3
**Test seams:** `planned_shopping` through `crates/mechanisms/tests/planned_shopping.rs`; the `p8` file through `crates/experiment/tests/lengnick.rs`; the 120-month fingerprint
**Test command:** `npm run check`

## Goal

Found by the economist's audit (2026-12-27). The top-up of links in `crates/mechanisms/src/market.rs` (~line 270) only adds links while a household has fewer than `known`; it never removes extras. IC-1 gives every household 7 links, so the `p8` sweep `known` ∈ {3, 4, 5, 6} runs as k = 7 (`visits` also stays 7). The pre-registered P8c result ("k ≤ 4 fails to self-organise") cannot be tested. The experiment-file test only checks that the override is declared, so it did not catch this. k = 10 works, since it adds links.

## Acceptance criteria

- [x] In a `p8` run with k = 3, every household has exactly 3 links to active sellers after the first tick, with no `visits` override in the k sweep; likewise for 4, 5 and 6. Tested by effect, not by declaration.
- [x] `known` drops surplus links, as the triage below says (route, stream and tests).
- [x] k = 7 (the base) and k = 10 runs are unchanged; the fingerprint of `main/0` is unchanged.

## Comments

**Economist triage (2026-12-27, on the user's request):** Ready-for-agent, Critical (adds draws), not blocked. Route: `known` drops surplus links, so the single `p8` file and its sweep work as declared (per-k starts need four more manifests and leave the trap open for other models). In `find_sellers` (`market.rs` ~250), before the top-up: for a household with more than `known` links to active sellers, order those links by seller id, shuffle them with `stream.for_entity(buyer).split(4)` on stream `search` (splits 1–3 are taken), keep the first `known`, set the rest to `Status::Ended` and remove them from `linked`. Links to closed sellers are neither counted nor dropped. No surplus: no draw, no transaction, so main/0 stays bit-identical. Kernel untouched. `visits` stays 7: N10 has n = 7 and a household asks min(k, n) sellers; each linked seller is visited at most once, so k links means at most k visits. Tests: (`planned_shopping.rs`) a household with 3 links and `known` 2 keeps exactly 2 of the same sellers; over 300 such households each seller is kept 200 ± 30 times (catches a bias to low ids); on the same seed the seller kept under `known` 1 is among those kept under `known` 2 (nested: k points share their random numbers); a household with exactly `known` links gives no `search` event. (`lengnick.rs`) run `p8` for 21 ticks at k = 3, 4, 5, 6, 10 and the base: after tick 1 and after tick 21 every household has exactly k links (7 for the base). The 120-month fingerprint is unchanged.

## Progress

- [x] A household with more than `known` links to active sellers ends the surplus and keeps `known` of its sellers (split 4 of `search`).
- [x] Unbiased (300 households, 200 ± 30), nested across k, silent when no surplus; `p8` keeps exactly k links at k = 3, 4, 5, 6, 10 and the base after days 1 and 21. Module descriptions declare the drop and split 4. Fingerprint unchanged.
