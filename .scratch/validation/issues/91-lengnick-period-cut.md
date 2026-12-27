# 91: Emergency cut for this month only as the primary rule, and the pilot rerun

**Status:** needs-triage
**Level:** Critical (money: wage payment in the reference)
**Blocked by:** 87 (resolved)
**SRS:** 17.3
**Test seams:** `tools/docking/lengnick/reference.test.ts` (`endOfMonth`'s emergency cut, `npm run test:lengnick`); the generated files; the fingerprint of `main/0` (`npm run check:lengnick`, `npm run check:fingerprint`), which changes on purpose and is updated once with `--update`
**Test command:** `npm run test:lengnick` while iterating; `npm run check` once; one run of `econlab-experiment` on `experiments/pilot.json` (heavy: alone)

## Goal

Carry out the protocol's 2026-12-28 amendment (`docs/docking/lengnick-2013.md`, Amendments), decided by the user after ticket 87's pilot (`docs/docking/lengnick-2013/pilot.md`): the A8 emergency cut applies to this month's pay only and the posted wage is left unchanged; the lasting cut becomes sensitivity run S4. Then rerun the pilot and let the economist judge it before ticket 88.

## Acceptance criteria

- [ ] The reference (`reference.ts`) applies the cut to this month's pay only by default: workers get ⌊m_f / l_f⌋, the posted wage stays, and the cut is still recorded with its old and new wage. The lasting cut is kept as an option for S4. Money stays exactly conserved.
- [ ] `generate.ts` sets employment `cut` = `period` in the shared manifest (so `ic1.json`, `ic2.json` and every label get it), and `sens-S4` overrides it to `lasting`. Regenerated files committed; only the intended ones change.
- [ ] The fingerprint of `main/0` is updated once, deliberately, and `npm run check` passes.
- [ ] The pilot (`experiments/pilot.json`) is rerun; `pilot.md` gains a second section with the same tables and threshold checks under the new rule, next to the first run's.
- [ ] The economist reads it and says: settles (go on to 88, and ticket 90 leaves needs-info) or not. If not, the next suspect is N1's unlimited carry-over of vacancies (N12, S5), and the user decides any further change by dated amendment.

## Comments

**Raised (Master, 2026-12-28)** after ticket 87. The engine already has employment `cut` = `period` (S4's mechanism), so the engine side is configuration only; the reference needs the option.
