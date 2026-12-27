# 91: Emergency cut for this month only as the primary rule, and the pilot rerun

**Status:** ready-for-agent
**Level:** Critical (money: wage payment in the reference)
**Blocked by:** 87 (resolved)
**SRS:** 17.3
**Test seams:** `tools/docking/lengnick/reference.test.ts` (`endOfMonth`'s emergency cut, `npm run test:lengnick`); the generated files; the fingerprint of `main/0` (`npm run check:lengnick`, `npm run check:fingerprint`), which changes on purpose and is updated once with `--update`
**Test command:** `npm run test:lengnick` while iterating; `npm run check` once; one run of `econlab-experiment` on `experiments/pilot.json` (heavy: alone)

## Goal

Carry out the protocol's 2026-12-28 amendment (`docs/docking/lengnick-2013.md`, Amendments), decided by the user after ticket 87's pilot (`docs/docking/lengnick-2013/pilot.md`): the A8 emergency cut applies to this month's pay only and the posted wage is left unchanged; the lasting cut becomes sensitivity run S4. Then rerun the pilot and let the economist judge it before ticket 88.

## Acceptance criteria

- [ ] The reference (`reference.ts`) applies the cut to this month's pay only by default: workers get ⌊m_f / l_f⌋, the posted wage stays, and the cut is still recorded with its old and new wage. The lasting cut is kept as an option for S4. Money stays exactly conserved. Parameter `cut: "period" | "lasting"` in `Params`, default `period`, passed to `endOfMonth`. Tests use the hand example in the triage comment (pay 75/75, firm keeps 1, posted wage 100, cut recorded 100→75, total 151, ω (80, 60)→(80, 75)). The existing lasting-cut tests keep their numbers under `cut: "lasting"`.
- [ ] `generate.ts` sets employment `cut` = `period` in the shared manifest (so `ic1.json`, `ic2.json` and every label get it), and `sens-S4` overrides it to `lasting`. Regenerated files committed; only the intended ones change.
- [ ] The `main/0` fingerprints are updated once each, deliberately: 120 months (`check:lengnick`), then 7,000 months (`check:fingerprint`, heavy, run alone). `npm run check` passes.
- [ ] The pilot (`experiments/pilot.json`) is rerun; `pilot.md` gains a second section with the same tables and threshold checks under the new rule, next to the first run's. Same tables and 87's six threshold tests. Also reported, not graded: cut share per firm-month and per cut against fn 24 (0.01, 0.006); the share of firms that cut in at least half the window's months; the mean share of employed workers paid less than the posted wage.
- [ ] The reference is rerun once under `period` (IC-1, seed 1, 600 months, heavy, run alone). Its months 150–300 and 450–600 fill the comparison column in place of ticket 80's.
- [ ] The economist reads it and says: settles (go on to 88, and ticket 90 leaves needs-info) or not. If not, the next suspect is N1's unlimited carry-over of vacancies (N12, S5), and the user decides any further change by dated amendment.

## Comments

**Raised (Master, 2026-12-28)** after ticket 87. The engine already has employment `cut` = `period` (S4's mechanism), so the engine side is configuration only; the reference needs the option.

**Economist triage (2026-12-28, on the user's request):** Ready-for-agent, Critical (money in the reference's wage payment), not blocked (87 resolved). The engine is configuration only: employment's `pay` pays `income` = the amount actually paid, `wage_cut` records old → ⌊wage · m / bill⌋ (at least 1), and `period` sets the wage back; with every worker linked all month that equals the reference's ⌊m / l⌋. Hand example for the reference test: m = 151, w = 100, l = 2, ω = (80, 60): each worker gets 75, the firm keeps 1, posted wage stays 100, `{firm 0, from 100, to 75}` recorded, total money 151, no profit share, ω → (80, 75) (ω rises only when actual pay is above it and never falls while employed).
- A9: a cutting firm pays no profit; buffer and next month's bill use the unchanged posted wage, so a firm whose revenue stays below its posted bill cuts every month. Implied by the rules, not a defect; report it.
- ω and A3: the satisfied test compares ω with the posted wage, not the pay, so a worker paid 0 at a firm posting w ≥ ω counts as satisfied and searches with π = 0.1 only. Implied by the rules; report it.
- Order: `vacancy_wage` runs on the month's first tick and the cut never changes the wage, so their order does not matter. Prices (mc = w / 63) keep the posted wage.
- "Settles" thresholds are 87's, unchanged; `wage.min` ≥ 53 is nearly automatic under `period` (only `vacancy_wage` moves the wage) but stays. Collapse: idle ≥ 25% or V ≥ 1,000.
- The 7,000-month fingerprint needs a 7,000-month run: heavy, run alone, apart from the pilot.

## Progress

- [x] Reference `endOfMonth`: `cut` = `period` (default) pays ⌊m/l⌋ for the month and keeps the posted wage; `lasting` kept for S4 (`Params.cut`).
- [x] `generate.ts`: shared employment `cut` = `period`, `sens-S4` = `lasting`; ic1.json, ic2.json, sens-S4.json regenerated.
- [x] `main/0` fingerprints updated once each: 120 months, 7,000 months (16 min 44 s).
- [x] Pilot rerun under `period` (3 seeds, 600 months, 261 s) and the reference rerun (IC-1, seed 1, 600 months, 15 s). Reported in `pilot.md`'s second section.
- [x] Economist's verdict (2026-12-28): not settled. Boom-bust cycles replace the wage trap. Next suspect is N1's vacancy carry-over (N12, S5). The user decides any amendment.
