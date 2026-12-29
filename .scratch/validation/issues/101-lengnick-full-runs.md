# 101: Lengnick full runs

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 100; scheduled after the EconLab build is finished (user, 2026-12-29)
**Blocks:** 81
**SRS:** 17.1, 17.3
**Test seams:** the `compare.ts --report` path writes `docs/docking/lengnick-2013/results.json`
**Test command:** `npm run check`

## Goal

Split from ticket 81 by the economist's triage, approved by the user (2026-12-29). Run the whole pre-registered design and the reference, in the order ticket 99 fixes, one process at a time. About 79 h for the engine and 4.5 h for the reference, about 3.5 days on this Mac. Scheduled, not dropped: it runs once the build is finished.

## Acceptance criteria

- [ ] main/0 matches its fingerprint before anything else runs.
- [ ] Every label runs: main, the reference (100 seeds), ic2, p6, p7h, p7c, p8, sens S1–S10, the circulation run.
- [ ] Each raw file's SHA-256 is logged before it is reduced; raw files may then be deleted.
- [ ] `results.json` is written by `compare.ts --report`.
- [ ] Results are bit-identical per environment; across platforms for `main/0`, which the fingerprint covers.

## Progress

## Comments
