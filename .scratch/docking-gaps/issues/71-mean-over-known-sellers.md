# 71: The mean price an agent sees, over its known sellers

**Status:** resolved
**Level:** Standard
**Blocked by:** 40, 68
**SRS:** 7.3
**Test seams:** ticket 68's module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's P_h is the mean price of a household's 7 known sellers (eq 11, p.108), a limited-information view. Add a known-sellers mode to ticket 68's rule: the mean is taken over the sellers the agent knows (ticket 40), with 68's rounding (nearest, ties to even). An agent with no known sellers keeps its last value.

## Acceptance criteria

- [x] Seven known sellers at 10, 10, 10, 10, 10, 10, 11 give 10. Six at 10, 10, 10, 11, 11, 11 give 10. At 11, 11, 11, 12, 12, 12 they give 12.
- [x] An agent with no known sellers keeps its value.
- [x] Reading only known sellers: changing an unknown seller's price changes nothing.
- [x] Runs are deterministic. 68's full-information mode is unchanged.

## Decisions

1. Split from 68 at the economist's triage of 70 (2026-12-20), with 68's approved criteria for this mode. Drafted by the Master, on the user's request.

## Progress

- [x] With `link`, each agent averages only its known active sellers, 68's rounding (7 at 10…11 → 10; 10,10,10,11,11,11 → 10; 11,11,11,12,12,12 → 12).
- [x] No known sellers keeps the value; an unknown seller's price changes nothing; runs are deterministic.
- [x] Install refuses a `link` type that is missing or lacks a Reference `buyer` or `seller`.
- [x] Review: no blocking findings; links looked up in a set, Lengnick cited in full, tests for inactive sellers, ended links and duplicate links.
