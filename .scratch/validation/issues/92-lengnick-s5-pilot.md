# 92: Pilot with one open vacancy per firm (S5), under the pre-registered rule

**Status:** needs-triage
**Level:** Critical (proposed: the gate for 88 and the reference's hiring rule)
**Blocked by:** 91 (resolved)
**SRS:** 17.3
**Test seams:** to be agreed at triage. Proposed: `tools/docking/lengnick/reference.test.ts` (the reference's one-vacancy option, `npm run test:lengnick`); `crates/experiment/tests/lengnick.rs` (the generated S5 pilot file)
**Test command:** `npm run test:lengnick` while iterating; `npm run check` once; one run of `econlab-experiment` on the S5 pilot file (heavy: alone)

## Goal

Carry out the test fixed by the protocol's second 2026-12-28 amendment (`docs/docking/lengnick-2013.md`, Amendments). Rerun ticket 91's pilot with S5 (at most one open vacancy per firm) and nothing else changed. Then apply the pre-registered outcome: S5 becomes the primary rule, or the rules are final.

## Acceptance criteria

- [ ] The reference (`reference.ts`) gains the S5 option, matching the engine's `inventory_pricing` `one_vacancy` (exact rule to be fixed at triage), off by default. Tests show a firm never holds more than one open vacancy with the option on, and today's behaviour with it off.
- [ ] `generate.ts` writes a pilot file with S5: the pilot's seeds, months and metrics, plus the `sens-S5` override. Regenerated files are committed, and only the intended ones change. The base manifests, the `main/0` fingerprints and every other label stay unchanged.
- [ ] The S5 pilot is run once (3 seeds, 600 months, heavy, alone). The reference is run once with S5 (IC-1, seed 1, 600 months).
- [ ] `pilot.md` gains a third section with the same tables, the six threshold tests and the not-graded figures, including the cut rate per firm-month against fn 24's 0.01.
- [ ] The economist applies the amendment's outcome rule as written, with no new judgement on the thresholds:
  - **All six hold:** the Master raises the ticket that swaps S5 and N1, as 91 did.
  - **Any test fails:** the rules are final. `delivery-order.md` moves on to 88, and ticket 90 leaves needs-info.
  - **The engine and the reference disagree:** stop and ask the user.

## Comments

**Raised (Master, 2026-12-28)** after ticket 91, on the economist's recommendation, decided by the user. The engine already has S5's mechanism (`sens-S5`: `inventory_pricing` `one_vacancy` = true), so the engine side is configuration only.
