# 38: Memory and expectations: `adaptive_expectations`

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none (check the design against ticket 37's mapping once it exists)
**SRS:** 7.2, 7.3, 23.9, 17.2, 3.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/` (Master's proposal: confirm at delivery)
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
- [ ] The module's descriptor (ticket 33) is complete.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
