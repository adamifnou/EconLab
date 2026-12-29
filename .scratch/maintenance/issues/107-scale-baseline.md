# 107: Scale baseline before Phase 3

**Status:** needs-triage
**Level:** Light (a measurement and a document)
**Blocked by:** none
**SRS:** 19.1
**Test seams:** none

## Goal

Measure again the SRS 19.1 target (50 years of daily ticks, 10,000 people, every Phase 2 mechanism, under one hour) and the 300,000-person case (`docs/research/2026-12-18-econlab-assessment.md` §6 item 7), with today's mechanisms. Ticket 44 checks the balance-sheet and flow matrices every tick. Without a baseline from before it, nobody can tell what 44 costs.

## Acceptance criteria

- [ ] A document under `docs/` with the model, the machine, release build times and peak memory, for both cases.
- [ ] Runs alone on the machine, and under 2 hours each (CLAUDE.md "Machine load"). A case that would take longer is measured on a shorter horizon and extrapolated, saying so.

## Decisions

1. The developer, on the user's request (2026-12-29). Triage: which model is "every mechanism", and the exact SRS wording of the target.
