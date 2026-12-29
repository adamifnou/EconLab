# 99: Lengnick pre-registration amendment

**Status:** resolved
**Level:** Light
**Blocked by:** none
**Blocks:** 100
**SRS:** 17.3
**Test seams:** none
**Test command:** none (a document)

## Goal

Split from ticket 81 by the economist's triage, approved by the user (2026-12-29). Write one dated Amendment to `docs/docking/lengnick-2013.md` that fixes, before any comparison, how the engine is judged against ticket 80's reference and which deviations are logged. No runs.

## Acceptance criteria

- [x] The Amendment holds the test against 80 as approved by the user (2026-12-29), word for word in substance:
  - Samples: the 100 `main` runs against 100 reference runs (`simulate({start:"ic1", seed: 1…100, burnIn: 1000, months: 6000})`, primary rules), both 1,000 + 6,000 months, both reduced by the same `stats.ts`. Independent samples, not paired.
  - Statistics, one value a run: P1(a) mean U_end, P1(b) max U_end, P1(c) 95th percentile of relative unsatisfied demand, P2 ρ, P3 ρ, P4 g1 of firm demand, P5 median s_t.
  - Each: two-sided Mann–Whitney (normal approximation, tie-corrected) at α = 0.01; Vargha–Delaney A with a 99% CI; Hodges–Lehmann shift with a 99% CI, also relative to the reference median.
  - No multiplicity correction (a rejection counts against docking; a correction would make passing easier). False-fail chance at most 1 − 0.99⁷ ≈ 6.8%.
  - A statistic is consistent if the test does not reject and A's 99% CI lies inside [0.29, 0.71]. The engine docks with the reference if all seven are consistent; otherwise the report says "differs on X" with the numbers. A difference leads to investigation, never tuning.
  - Reported, not graded: P5 skewness, mean V, idle firm-months, cut rate, both price indices, N5 fallbacks.
- [x] Definitions of P1's cycle length and Fig 7's quarterly aggregation and detrending.
- [x] The butterfly run of §7.10: carried by ticket 102 (the user chose a ticket, 2026-12-29).
- [x] A money-circulation run (§7.10): a short run with `every: 1` and the money metrics only, its size stated (under two hours).
- [x] The deviation log: IC-2 start stock and d_old (360/600 in the engine, 324/540 in the reference); one fixed IC-1/IC-2 draw in the engine against a draw per seed in the reference; P8 at 50 runs a point against the paper's 2,500; P7 as 20 histories × 125 continuations; P6 from tick 0; the A8/S4 swap and the S5 outcome (the paper is not reproduced under its stated rules); the cut rate, 19–23% of firm-months against fn 24's 1%; P8c's 0.008 limit is ours; the unweighted price index pulled down by idle firms, so P2 is reported beside S3; the reference's f64 x^0.9.
- [x] The run schedule: main/0 and its fingerprint check, the rest of main, the reference, ic2, p6, p7h then p7c, p8, sens, the circulation run; one process at a time. Full runs only after the EconLab build is finished (user, 2026-12-29).
- [x] The economist passes the Amendment and the user approves it.

## Progress

- The economist passed the amended text (2026-12-29); the user approved it and the merge (2026-12-29).

- Amendment "2026-12-29, second" written from the economist's drafts; the economist's review (one blocking finding: A's CI method; three wording fixes) applied.
- Schedule differs from the draft above on purpose: `circ` runs first, since it takes minutes and may run before the build is finished; the butterfly run is added last, carried by ticket 102.

## Comments
