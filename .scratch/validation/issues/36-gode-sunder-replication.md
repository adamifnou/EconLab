# 36: Gode and Sunder replication and report

**Status:** resolved
**Level:** Critical
**Blocked by:** 32, 33, 35
**SRS:** 17.1, 17.3, 9.1, 2.2
**Test seams:** the experiment file through `crates/experiment`; the clean-room reference in `tools/docking/gode-sunder/` with its own tests; the comparison script run by `npm run check` (Master's proposal: confirm at delivery)
**Test command:** `npm run check`

## Goal

A clean-room TypeScript reference in `tools/docking/gode-sunder/`, written by `qa` from ticket 34's protocol alone; an experiment file; a comparison script; and `docs/docking/gode-sunder-1993-results.md`. The user approves the final report.

## Acceptance criteria

- [x] The record shows `qa` wrote the reference from ticket 34 alone.
- [x] `npm run check` reruns S1, S2 and S4 from source.
- [x] S3 is reported pass or fail, never tuned.
- [x] The results document lists deviations, the sensitivity to period length, the generated ODD description, and the commit and environments.
- [x] The docking numbers are bit-identical on CI's Linux x86_64 runner and on Apple Silicon. If so, propose amending ADR 0002 (the user approves).
- [x] The economist reviewer passes the report, and the user approves it.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. Seams confirmed by the user at delivery (2026-12-20), and the feature branch may be pushed so CI's Linux runner checks the fingerprint before the merge.
3. Design (Master, 2026-12-20):
   - **R2 rule.** `double_auction` gets a third rule value, `zi_constrained_ignore`: orders are drawn over the whole range lowest..highest; a bid above the unit's value or an ask below its cost is ignored and the turn is used up (protocol A3). The period-end rule is ZI-C's.
   - **Event records.** An experiment file may list `"events": ["trade", ...]`. The output then holds an `events` array, one record per event of a listed kind, in run order: `{"scenario", "seed", "tick", "kind", "related": [entity ids], "changes": [[entity, name, signed amount], ...]}`, the changes being resource amounts and whole-number property changes, per entity and name, summed within the event. A trade gives the price (money), both traders' gains (surplus) and the unit.
   - **Engine inputs** in `docs/docking/gode-sunder-1993/`: one manifest per market (`market-N.json`, protocol 3.2, buyers' money sized per the economist's note 3) and one experiment file per market (`market-N.experiment.json`) with scenarios `zi_c`, `zi_u`, `zi_c_ignore` and the R3 caps. R1 and R4 use extra manifests there.
   - **Clean-room reference** in `tools/docking/gode-sunder/`, written by a fresh `qa` given only the protocol and this Decisions section: `reference.ts` exports `SCHEDULES` and `simulate({ market, rule: "zi_c" | "zi_u", periods, seed, cap? })`, returning one record per period: `{ trades: [{ buyer, seller, price, value, cost }], capped }`, buyer and seller being the trader's index 0–5 on its side as in protocol 3.2. Its own seeded generator, no dependencies, with vitest tests (`reference.test.ts`).
   - **Comparison** in `tools/docking/gode-sunder/compare.ts`, run with Node by `npm run check`: runs the engine's experiment files (release build) and the reference, turns both into the same period records, checks the reference's schedules against the manifests, gates S2 (a–c) and S4 (TOST) and the ZI-U transcription check, and compares a SHA-256 fingerprint of the engine's records with the committed `fingerprint.txt`. Statistics live in `stats.ts`, tested in `stats.test.ts`. `--report` also runs S3, R1–R4 and the RMSD with and without zero-surplus trades, and writes the numbers the results document quotes.

## Progress

- Clean-room reference (`tools/docking/gode-sunder/reference.ts`, 9 tests): a fresh `qa` given only `docs/docking/gode-sunder-1993.md`, the Decisions section above, `package.json` and `vite.config.ts`, and told not to open `crates/`, `ui/`, `docs/docking/gode-sunder-1993/`, other tickets or any Rust file. It reported reading nothing else. Its own choices: trader drawn uniformly over both sides pooled; every step counts as a submission; xoshiro128** generator; a period ending on the cap's last submission is not marked capped.

- `double_auction` rule `zi_constrained_ignore` (R2): whole-range draws, out-of-limit orders ignored, never a loss.
- Experiment files list event kinds to record; the output's `events` array holds one record per event with summed changes.
- Engine inputs in `docs/docking/gode-sunder-1993/` (five markets, sensitivity runs, R1 and R4 variants).
- `stats.ts`: one-sided paired Wilcoxon, TOST, two-sample KS, bootstrap predictive interval, OLS.
- `metrics.ts`: engine output to period records; efficiency, last-third RMSD (with and without zero-surplus trades), fn 9 dispersion, Fig 6 curve.
- `gates.ts`: S2 (a–c), S4 TOST with KS diagnostic, ZI-U transcription check, schedule equality.
- `compare.ts`: `npm run check` reruns the five markets in the engine and the reference, gates S2, S4 and the transcription check, and compares the fingerprint. All pass on Apple Silicon; `--report` wrote `docs/docking/gode-sunder-1993/results.json`.
- Review: `reviewer` (two blocking: Linux run pending, results commit; nine non-blocking, all fixed) and `economist` (FAIL: R4/R1 lacked price-dependent measures; fixed), then both passed the fixes. Fresh `qa` VERIFY passed.
- Linux x86_64 CI (run 50664469645, commit 684dac2) gave the same fingerprint as Apple Silicon.
- The user approved the results report and the ADR 0002 amendment (2026-12-20).

## Comments

**Economist, re-triage of ticket 34 against the paper (2026-12-19):** The schedules exist only as graphs and are digitised. S3 now covers the 5 ZI-C cells (each a mean over n = 6 periods); the ZI-U row of Table 2 becomes a transcription check, not part of S3.

**Economist, review of ticket 35 (2026-12-20), notes for this ticket:**

1. Under ZI-C the period runs until the zero-surplus connector units trade, and they can only trade at exactly the equilibrium price (protocol §7 and A9). Every ZI-C period then trades 30, 30, 12, 18 and about 20.4 units, against Fig 6's 27, 27, 8, 17 and 19. These forced trades tend to come last, which lowers S2(b)'s "last ⌈n/3⌉ trades" RMSD and steepens the Table 1 slope in ZI-C's favour. Efficiency and fn 9 dispersion are unaffected. Report RMSD with and without the zero-surplus trades, or lean on R3.
2. R2 (draw 1..200 and ignore invalid ZI-C orders, protocol A3) cannot be run: `double_auction` 1 has no such rule value. This ticket needs a module change first, for example a `zi_constrained_ignore` rule value, built test-first.
3. Money is not re-endowed each period. Size buyers' money as at least 200 × units × periods (a market 1 buyer needs 1,200 per period). Running short stops the run with an error rather than biasing it.

Economist's scratch run of `double_auction` 1 (3,000 periods, seed 99): ZI-C efficiency 99.86, 99.77, 99.60, 99.49, 97.31% for markets 1–5; ZI-U exactly 90.00, 90.00, 76.74, 48.80, 86.03; the cap was never hit.
