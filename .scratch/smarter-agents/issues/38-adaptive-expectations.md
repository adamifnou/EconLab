# 38: Memory and expectations: `adaptive_expectations`

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none (check the design against ticket 37's mapping once it exists)
**SRS:** 7.2, 7.3, 23.9, 17.2, 3.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

An Information-category module keeps an expected value e of an observed own property, updated as e += λ(x − e), with λ per agent (ADR 0011). It stores a fixed-point value plus an exact remainder, so there is no rounding bias. A plain floor would stall: x = 10, e = 9, λ = 50% gives ⌊0.5⌋ = 0, so e stays at 9 forever, while from 11 it reaches 10. Opens Phase 3 (the user's earlier decision: expectations before banking).

Out of scope: moving averages over a window of periods.

## Acceptance criteria

- [ ] With constant input, e reaches x exactly from above and from below.
- [ ] After a step from 100 to 200 at λ = 25%, e equals 200 − 100·0.75^t within resolution for every t ≤ 20 (t = 1 gives 125, t = 2 gives 143.75).
- [ ] It reads only the agent's own properties.
- [ ] It is opt-in: existing manifests run identically.
- [ ] Checkpoint and resume match an uninterrupted run.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. The user, at delivery (2026-12-19): the descriptor criterion moves to ticket 33, whose catalogue test will cover this module. The test seam is confirmed.
3. The user, at delivery (2026-12-19): module `adaptive_expectations`, category Information. Parameters: `agent` (entity type), `observed` (an own whole-number property), `expected` (an own whole-number property holding e in hundredths of `observed`'s unit, so 143.75 is 14375), `carry` (an own whole-number property holding the remainder, 0 to 99), `speed` (λ, a per-agent percentage from 0 to 100). It runs daily in the `planning` phase (superseded by decision 4). Each agent: d = 100·x − E; n = λ·d + C; E += n div 100 (floor); C = n mod 100 (Euclidean). Because e lives in ordinary properties, checkpoints carry it.
4. The user, at review (2026-12-19): the update runs in the `information` phase (SRS 12.2), so planning always sees today's expectation whatever the module order.

## Progress

- Step response: e follows 200 − 100·0.75^t in hundredths with a carry (`adaptive_expectations` module, Information).
- Constant input converges exactly; agents follow only their own settings; checkpoint and resume match; install refuses bad settings; opt-in pinned by checkpoint_compat.rs.
- Review round: update moved to the information phase; unused interface dropped; read errors no longer reported as overflow; timing and starting carry documented.
