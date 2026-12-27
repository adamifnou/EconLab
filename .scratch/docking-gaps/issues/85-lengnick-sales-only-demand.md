# 85: Sales-only demand for Lengnick sensitivity run S1

**Status:** needs-triage
**Level:** Standard
**Blocked by:** 43
**SRS:** 17.3

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §4 A2 and §7.9 S1: d_old counts units *sold* instead of units requested. `planned_shopping` writes only `requested` and `shortfall`; no per-firm sales property exists for `adaptive_expectations` to observe, so `experiments/sens-S1.json` is not written.

## Acceptance criteria

- [ ] A firm property holding the goods it sold in the period (summed over the month), written by an existing module's option.
- [ ] `sens-S1` overrides `adaptive_expectations` to observe it. Generated; covered by ticket 43's experiment-file test.
