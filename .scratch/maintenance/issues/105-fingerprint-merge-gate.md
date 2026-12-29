# 105: The 7,000-month Lengnick fingerprint gates every merge

**Status:** ready-for-agent
**Level:** Light
**Blocked by:** none
**SRS:** 16.4, 17.3
**Test seams:** none

## Goal

Docking waits until after the build (user, 2026-12-29), so a change that moves the docked dynamics must be caught when it merges, not at ticket 101. `npm run check:fingerprint` (one seed, 7,000 months, about 18 minutes) already runs as its own CI job (`.github/workflows/check.yml`). `npm run check` runs only the 120-month version, which misses states that appear late in a run, such as firms with no workers.

## Acceptance criteria

- [ ] The `deliver` skill's merge gate requires the feature branch's CI `fingerprint` job to be green, for every ticket that touches `crates/`. It never runs on the local machine.
- [ ] `docs/docking/lengnick-2013/README.md` says so.

## Decisions

1. The economist and the developer, on the user's request (2026-12-29). The user confirmed that the gate is the CI job, not a local run.
