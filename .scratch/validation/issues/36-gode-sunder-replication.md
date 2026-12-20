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

**Economist, review of ticket 35 (2026-12-20), notes for this ticket:**

1. Under ZI-C the period runs until the zero-surplus connector units trade, and they can only trade at exactly the equilibrium price (protocol §7 and A9). Every ZI-C period then trades 30, 30, 12, 18 and about 20.4 units, against Fig 6's 27, 27, 8, 17 and 19. These forced trades tend to come last, which lowers S2(b)'s "last ⌈n/3⌉ trades" RMSD and steepens the Table 1 slope in ZI-C's favour. Efficiency and fn 9 dispersion are unaffected. Report RMSD with and without the zero-surplus trades, or lean on R3.
2. R2 (draw 1..200 and ignore invalid ZI-C orders, protocol A3) cannot be run: `double_auction` 1 has no such rule value. This ticket needs a module change first, for example a `zi_constrained_ignore` rule value, built test-first.
3. Money is not re-endowed each period. Size buyers' money as at least 200 × units × periods (a market 1 buyer needs 1,200 per period). Running short stops the run with an error rather than biasing it.

Economist's scratch run of `double_auction` 1 (3,000 periods, seed 99): ZI-C efficiency 99.86, 99.77, 99.60, 99.49, 97.31% for markets 1–5; ZI-U exactly 90.00, 90.00, 76.74, 48.80, 86.03; the cap was never hit.
