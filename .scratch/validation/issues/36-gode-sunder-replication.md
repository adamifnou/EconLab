# 36: Gode and Sunder replication and report

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 32, 33, 35
**SRS:** 17.1, 17.3, 9.1, 2.2
**Test seams:** the experiment file through `crates/experiment`; the clean-room reference in `tools/docking/gode-sunder/` with its own tests; the comparison script run by `npm run check` (Master's proposal: confirm at delivery)
**Test command:** `npm run check`

## Goal

A clean-room TypeScript reference in `tools/docking/gode-sunder/`, written by `qa` from ticket 34's protocol alone; an experiment file; a comparison script; and `docs/docking/gode-sunder-1993-results.md`. The user approves the final report.

## Acceptance criteria

- [ ] The record shows `qa` wrote the reference from ticket 34 alone.
- [ ] `npm run check` reruns S1, S2 and S4 from source.
- [ ] S3 is reported pass or fail, never tuned.
- [ ] The results document lists deviations, the sensitivity to period length, the generated ODD description, and the commit and environments.
- [ ] The docking numbers are bit-identical on CI's Linux x86_64 runner and on Apple Silicon. If so, propose amending ADR 0002 (the user approves).
- [ ] The economist reviewer passes the report, and the user approves it.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress

## Comments

**Economist, re-triage of ticket 34 against the paper (2026-12-19):** The schedules exist only as graphs and are digitised. S3 now covers the 5 ZI-C cells (each a mean over n = 6 periods); the ZI-U row of Table 2 becomes a transcription check, not part of S3.
