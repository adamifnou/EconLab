# 112: Rules read market signals

**Status:** needs-triage
**Level:** Critical
**Blocked by:** none
**SRS:** 11.2, 2.2, 3.2
**Test seams:** to agree at triage

## Goal

A declarative rule can read the agent's known mean price and its own recent history, not only its current values. This enables imitation, such as newcomers anchoring on the market (ticket 30, decision 4) and saving more after bad times, without hard-coding either (the spec's weakness W5).

## Acceptance criteria

To write at triage. The kernel must stay free of any mechanism.
