# 86: Search weight employees + 1 for Lengnick sensitivity run S8

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 43
**SRS:** 17.3

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §4 N5 and §7.9 S8: the size-proportional draw uses weight employees + 1, so firms with no workers can still be found. `planned_shopping.search_weight` names a property, and no module keeps employees + 1, so `experiments/sens-S8.json` is not written.

## Acceptance criteria

- [ ] An option that gives each firm weight employees + 1 in the draw (an offset on `search_weight`, or a property kept by `employment`).
- [ ] `sens-S8` sets it. Generated; covered by ticket 43's experiment-file test.

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Standard, blocked by 43. Route: `search_weight_offset` (whole number ≥ 0, default 0) on `planned_shopping`, added to every weight in the price- and quantity-search draws; N5 and N13 share the size draw, so S8 covers both (say so). sens-S8 sets it to 1. Example: firms with 0, 1, 9 employees get weights 1, 2, 10, W = 13; u in 0..12 picks A at 0, B at 1–2, C at 3–12 (without the offset: 0, 1/10, 9/10). Criteria: offset 0 is bit-identical to today; offset ≥ 1 keeps W > 0, so `fallbacks` stays 0. The l_f lag stays. Test: `cargo test -p econlab-mechanisms --test price_search --test quantity_search`.

## Progress

- [x] 1. Price search adds `search_weight_offset` to every `search_weight` weight (shared parser; the quantity-search draw and the "needs search_weight" refusal came in the same change, tests follow).
- [x] 2. Quantity search: offset 1 keeps `fallbacks` at 0 and draws in proportion to weight + 1 (test passed at once; fails with the offset removed).
- [x] 3. planned_shopping refuses a negative offset and an offset without `search_weight` (passed at once; each guard checked by removing it).
- [x] 4. `experiments/sens-S8.json` generated with `planned_shopping.search_weight_offset` = 1; pinned by the ticket 43 experiment-file test.
