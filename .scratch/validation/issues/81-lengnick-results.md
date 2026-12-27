# 81: Lengnick runs, comparison and report

**Status:** needs-info
**Level:** Critical
**Blocked by:** 43, 80, 84, 85, 86
**SRS:** 17.1, 17.3
**Test seams:** `tools/docking/lengnick/compare.ts` with its statistics in `stats.ts` and tests in `stats.test.ts`, run by `npm run check` on the fingerprinted run; `--report` runs the full design and writes `docs/docking/lengnick-2013/results.json`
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

## Progress

## Comments

**Economist triage (2026-12-27, on the user's request):** Status needs-info: waits on the user's compute decision. Critical. Blocked by 43, 80, 84, 85, 86 and 84's command-line branch path. Pre-register in dated protocol Amendments: P6 runs from tick 0, x_i from the generator, one IC-2 draw, cyclic sellers if kept, any trims. Proposed test against 80: 20 runs a side, 1,000 + 1,000 months, two-sided Mann–Whitney at α = 0.01 on P1(a–c), the P5 median and P4's g1, with effect sizes (non-rejection is not equivalence). Missing metrics: money totals by type (§7.10, P6's Δm), a short daily-row run for money circulation, authority `issued`. P4's firm-size `values` are 600k numbers a run: compute g1 while streaming or the output reaches about 1 GB. S3 needs no new property: prices move only at month start, so the sales-weighted index is exactly `sales_money / sales_goods`. Compute (economist): do not trim yet; first a profiling ticket (3–5× looks realistic), then run off this machine (independent per seed); trims only by amendment (P8 θ and k sweeps 50 → 20 runs a point, P7 125 → 50 continuations), never P1–P6.
