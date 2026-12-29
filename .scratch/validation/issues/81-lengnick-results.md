# 81: Lengnick runs, comparison and report

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 101, 102 (99 → 100 → 101; 43, 80, 84–92 and 98 are resolved)
**SRS:** 17.1, 17.3
**Test seams:** none (the report; tooling is ticket 100, runs ticket 101)
**Test command:** `npm run check`

## Goal

Run the pre-registered design of ticket 37 (protocol §6–§7) on ticket 43's inputs, compare with ticket 80's reference, and write `docs/docking/lengnick-2013-results.md`. Split from ticket 43 (user, 2026-12-27); carries 43's original acceptance criteria.

## Acceptance criteria

- [ ] Before any comparison, the distributional test against the reference (statistics, test, α, N) is pre-registered in the protocol's Amendments, reviewed by the economist and approved by the user.
- [ ] Relational equivalence to the published results, per ticket 37's criteria P1–P8, each reported pass or fail, never tuned.
- [ ] Distributional equivalence against ticket 80's clean-room reference.
- [ ] Deviations are logged, with the sensitivity runs S1–S10 and the reported-only items of §7.10.
- [ ] Results are bit-identical per environment; across platforms for `main/0`, which the fingerprint covers (ticket 43).
- [ ] The economist reviewer passes the report, and the user approves it.

## Decisions

1. Split from ticket 43 by the user (2026-12-27). The run schedule follows ticket 43's measured timing and the user's decision on it.
2. Split (user, 2026-12-29, on the economist's triage): 99 pre-registration amendment, 100 comparison tooling and one file per seed, 101 full runs. This ticket keeps the report: `docs/docking/lengnick-2013-results.md` grading P1–P8 and the test against 80, every deviation logged, passed by the economist and approved by the user. The user approved the test against 80 as proposed (2026-12-29); ticket 99 writes it.
3. Compute (user, 2026-12-29): the full design (about 3.5 days) is scheduled to run once the EconLab build is finished, not dropped (ticket 101's row in `.scratch/delivery-order.md`). Until then, only small experiments, each under two hours.

## Progress

**Speed after ticket 90 (2026-12-29):** main/0 runs 1.96× faster (p8 k = 3: 1.98×, θ = 0.10: 1.88×), results bit-identical. The full design's cost falls from about 147 core-hours to about 75–78, about 3.2 days in series on this machine. See ticket 90's Progress for the timings.

## Comments

**Economist triage (2026-12-27, on the user's request):** Status needs-info: waits on the user's compute decision. Critical. Blocked by 43, 80, 84, 85, 86 and 84's command-line branch path. Pre-register in dated protocol Amendments: P6 runs from tick 0, x_i from the generator, one IC-2 draw, cyclic sellers if kept, any trims. Proposed test against 80: 20 runs a side, 1,000 + 1,000 months, two-sided Mann–Whitney at α = 0.01 on P1(a–c), the P5 median and P4's g1, with effect sizes (non-rejection is not equivalence). Missing metrics: money totals by type (§7.10, P6's Δm), a short daily-row run for money circulation, authority `issued`. P4's firm-size `values` are 600k numbers a run: compute g1 while streaming or the output reaches about 1 GB. S3 needs no new property: prices move only at month start, so the sales-weighted index is exactly `sales_money / sales_goods`. Compute (economist): do not trim yet; first a profiling ticket (3–5× looks realistic), then run off this machine (independent per seed); trims only by amendment (P8 θ and k sweeps 50 → 20 runs a point, P7 125 → 50 continuations), never P1–P6.

**Economist audit (2026-12-27, on the user's request):** Not ready to run. Blockers now 84 (p6, p7c), 87 (pilot of `main/0` against 80's collapse: the gate), 88 (cut, money-by-type and zero-employee metrics), 89 (the P8c k sweep never goes below 7) and 90 (profiling). After 87 and 88, these can run first: main, ic2, sens-S1 to S10, and the p8 κ and θ sweeps. The p8 k sweep waits for 89; p7h waits with p6 and p7c for 84, which moves it onto the helicopter start. The first criterion (pre-registering the test against 80) is still open. Also log as a deviation: IC-2 firms start with 360 goods and d_old 600 in the engine but 324 and 540 in the reference (README's last bullet against 80's interpretation 4); it fades in the burn-in. `compare.ts` must compute P4's g1 while it reads firm sizes, or a run's output is about 1 GB. Run plan: seeds main 100, ic2 20, sens 20 each, p8 50 a point; 1,000 + 6,000 months for main and ic2, 1,000 + 1,000 for p8 and sens, burn-in cut in the analysis; sens compared with the first 1,000 measured months of main/0 to main/19; one experiment process at a time on this machine, so the bulk belongs elsewhere; trims only by dated amendment, never to P1–P6.

**Economist triage (2026-12-29, on the user's request; 84 and 98 now resolved):** Status stays needs-info, Critical. Two user decisions remain: (1) compute: run here in series, about 79 h engine + 4.5 h reference ≈ 3.5 days, no trims; (2) approve the pre-registered test against 80: 100 `main` runs against 100 reference runs (IC-1, seeds 1–100, 1,000 + 6,000 months), on P1(a), P1(b), P1(c), P2 ρ, P3 ρ, P4 g1 and the P5 median; two-sided Mann–Whitney (tie-corrected) at α = 0.01, no multiplicity correction (it would make passing easier; false-fail chance ≤ 6.8%); a statistic is consistent if not rejected and Vargha–Delaney A's 99% CI lies in [0.29, 0.71]; docks if all seven are consistent, else "differs on X", investigated, never tuned. Proposed split: 81a pre-registration amendment (Light), 81b `stats.ts`/`compare.ts` tooling plus one file per seed from the generator (Critical), 81c the runs (Critical), 81d the report (Critical), each blocked by the one before. Gaps: `run_in_order` keeps every run in memory (main ≈ 70M firm-size values, p8 ≈ 170M), so the generator must write one file per seed and drop `firm_size` where unused; no daily-row circulation run; butterfly run has no file or mechanism (ticket or "not run"); P1 cycle length and Fig 7 aggregation need definitions; deviations to log listed in the economist's report (IC-2 360/600 vs 324/540, fixed IC draws, P8 50 vs 2,500 runs, P7 split, P6 from tick 0, A8/S4 swap and S5 outcome, cut rate 19–23% vs 1%, P8c 0.008, unweighted index vs S3, reference f64 x^0.9). All experiment files match §6–7.
