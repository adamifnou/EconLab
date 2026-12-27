# 86: Search weight employees + 1 for Lengnick sensitivity run S8

**Status:** needs-triage
**Level:** Standard
**Blocked by:** 43
**SRS:** 17.3

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §4 N5 and §7.9 S8: the size-proportional draw uses weight employees + 1, so firms with no workers can still be found. `planned_shopping.search_weight` names a property, and no module keeps employees + 1, so `experiments/sens-S8.json` is not written.

## Acceptance criteria

- [ ] An option that gives each firm weight employees + 1 in the draw (an offset on `search_weight`, or a property kept by `employment`).
- [ ] `sens-S8` sets it. Generated; covered by ticket 43's experiment-file test.
