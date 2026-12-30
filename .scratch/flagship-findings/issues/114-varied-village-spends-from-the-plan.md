# 114: `varied-village` spends from the plan

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none
**SRS:** 4.3, 8.5, 17.2
**Test seams:** `examples/varied-village.json` through `crates/bench/tests/varied_village.rs`, plus a 20-seed count (economist, 2026-12-30)
**Test command:** `cargo test`

## Goal

Ticket 70 lets households spend from a plan, but `examples/varied-village.json` never turns it on. Households there still buy only need plus reserve (`crates/mechanisms/src/subsistence.rs:172`). A worker earns about 600 a day and spends about 450, so money drains from bakeries into households. On seed 18, bakery money falls from 441,760 to 9,515. Wages then collapse (ticket 113). Switch the example to `planned_spending`, with `random_need` reading the `plan` and a reserve of 0.

## Acceptance criteria

- [ ] `examples/varied-village.json` uses `planned_spending`, and `random_need` reads `plan` with a reserve of 0. The file is in canonical form.
- [ ] Money and goods are conserved over a year's run.
- [ ] On seeds 1–20, with the current defaults, fewer than 2 runs end with one distinct wage or a median wage of 5 or less (the economist's proposed threshold).
- [ ] Changed fixtures (`tests/fixtures/varied-village-day-20.json`, experiment tests pinned on varied-village) are regenerated, with the reason recorded here. `docs/models/varied-village.md` is regenerated.

## Decisions

1. Raised from ticket 113's triage by the economist (2026-12-30); approved by the user.
2. The economist has not checked that spending from the plan stops the collapse. If it does not, stop and report back.
3. The 20-seed count is heavy: run it alone (CLAUDE.md, Machine load).

## Progress
