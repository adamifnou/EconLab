# 92: Pilot with one open vacancy per firm (S5), under the pre-registered rule

**Status:** ready-for-agent
**Level:** Critical (the gate for 88, and the reference's hiring rule)
**Blocked by:** 91 (resolved)
**SRS:** 17.3
**Test seams:** `tools/docking/lengnick/reference.test.ts` (`Params.oneVacancy`: the hand examples and a `simulate` hook test at `decided`, `npm run test:lengnick`); `crates/experiment/tests/lengnick.rs` (the S5 pilot file equals `pilot.json` plus exactly the `sens-S5` override); the base files and fingerprints stay byte-identical
**Test command:** `npm run test:lengnick` while iterating; `npm run check` once; one run of `econlab-experiment` on the S5 pilot file (heavy: alone)

## Goal

Carry out the test fixed by the protocol's second 2026-12-28 amendment (`docs/docking/lengnick-2013.md`, Amendments). Rerun ticket 91's pilot with S5 (at most one open vacancy per firm) and nothing else changed. Then apply the pre-registered outcome: S5 becomes the primary rule, or the rules are final.

## Acceptance criteria

- [ ] The reference (`reference.ts`) gains the S5 option, `Params.oneVacancy`, default false, matching the engine's `inventory_pricing` `one_vacancy` by the rule in the triage comment. Tests use the triage's hand examples, show at most one open vacancy per firm at `decided` in every month with the option on, and today's behaviour with it off.
- [ ] `generate.ts` writes a pilot file with S5: the pilot's seeds, months and metrics, plus the `sens-S5` override. Regenerated files are committed, and only the intended ones change. The base manifests, the `main/0` fingerprints and every other label stay unchanged.
- [ ] The S5 pilot is run once (3 seeds, 600 months, heavy, alone). The reference is run once with S5 (IC-1, seed 1, 600 months).
- [ ] `pilot.md` gains a third section with the same tables, the six threshold tests and the not-graded figures, each of the six tests also applied to the reference. Sanity line: engine V ≤ 100 in every month (S5 caps it at F); if it fails, that is a bug, not a verdict. Not graded: the cut rate per firm-month against fn 24's 0.01, the correlation of U and V, the share of months with U_end ≤ 16 and with U_end ≥ 100, and peak V.
- [ ] The economist applies the amendment's outcome rule as written, with no new judgement on the thresholds:
  - **All six hold:** the Master raises the ticket that swaps S5 and N1, as 91 did.
  - **Any test fails:** the rules are final. `delivery-order.md` moves on to 88, and ticket 90 leaves needs-info.
  - **The engine and the reference disagree:** stop and ask the user.

## Comments

**Raised (Master, 2026-12-28)** after ticket 91, on the economist's recommendation, decided by the user. The engine already has S5's mechanism (`sens-S5`: `inventory_pricing` `one_vacancy` = true), so the engine side is configuration only.

**Economist triage (2026-12-28, on the user's request):** Ready-for-agent, Critical (the gate for 88, and the reference's hiring rule). Blocked only by 91, which is resolved and merged.

- **Engine:** configuration only (`crates/mechanisms/src/inventory_pricing.rs`). At the month-start refresh, the marked worker is released and L* drops by 1. Then max(0, L* − l) vacancies open; above 1, only one opens and L* becomes l + 1. At the hire decision, if a vacancy is already open, neither L* nor the vacancies change. The price raise is unaffected.
- **Reference rule, `Params.oneVacancy` (default false).** When on:
  - (a) Right after `releaseMarked`: if target − l > 1, set target = l + 1.
  - (b) In `decideHiring`'s hire branch: if vacancies(f) ≥ 1, leave target unchanged. It still returns "hire", so the price logic is untouched.
  - When off, nothing changes.
- **Known difference, not S5's:** in the reference a quit opens a vacancy at once (`reference.ts` reads target − l live); in the engine it opens at the next refresh. Mid-month quits can therefore briefly give the reference more than one vacancy. This is base N1 behaviour in both, so keep it, and check "at most one" at the `decided` stage.
- **Hand examples, option on:**
  - l=3, target=6, low stock: target becomes 4, the decision raises it no further, vacancies = 1. Off: target 7, vacancies 4.
  - l=3, target=3, low stock: target 4, vacancies 1.
  - l=3, target=6, one marked worker released: l=2, target 5, capped to 3, vacancies 1.
  - A `simulate` hook test: with the option on, every firm has at most 1 vacancy at `decided` in every month.
- **Run and report:** the engine with S5 (3 seeds, 600 months, heavy, alone) and the reference with S5 (IC-1, seed 1, 600 months). pilot.md's third section gets the same tables per seed and the six tests, each also applied to the reference, plus the sanity line and the not-graded figures in the acceptance criteria. The economist then applies the amendment's outcome rule as written, with no new judgement.

## Progress

- [x] Reference rule (a): `releaseMarked` caps the target at staff + 1 with `oneVacancy` (hand example 3).
- [x] Reference rule (b): `decideHiring` opens no second vacancy with `oneVacancy`, still returns "hire" (hand examples 1, 2).
- [x] `Params.oneVacancy` (default false) reaches `simulate`: at most one vacancy per firm at `decided` with it on; off unchanged (hand examples off; reviewer hashed `simulate` output against develop's, identical).
- [x] `generate.ts` writes `experiments/pilot-S5.json`: the pilot plus exactly the `sens-S5` override; no other generated file changes.
- [x] S5 pilot run (3 seeds, 600 months, 261 s) and reference with S5 (IC-1, seed 1, 600 months); pilot.md third section with tables, six tests for both, sanity line and not-graded figures.
- [x] Reviewer and economist: no blocking findings. Outcome (economist): any test fails, engine and reference agree; rules final, 88 next, 90 leaves needs-info.
