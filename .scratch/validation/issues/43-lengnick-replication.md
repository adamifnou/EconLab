# 43: Lengnick replication and report

**Status:** needs-info
**Level:** Critical
**Blocked by:** 32, 33, 37, 38, 39, 40, 41, 42, 54–68, 71
**SRS:** 17.1, 17.3
**Test seams:** the experiment file through `crates/experiment`; the comparison against ticket 37's pre-registered statistics (Master's proposal: confirm at delivery)
**Test command:** `npm run check`

## Goal

Express Lengnick (2013) as a manifest built from tickets 38–41 and test the criteria pre-registered in ticket 37.

**Needs the user:** whether to pay for a clean-room macro reference implementation for distributional equivalence.

## Acceptance criteria

- [ ] Relational equivalence to the published results, per ticket 37's criteria.
- [ ] Distributional equivalence against a clean-room reference, if the user approves its cost.
- [ ] Deviations are logged.
- [ ] Results are bit-identical across the supported environments.
- [ ] The economist reviewer passes the report.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** The helicopter drop (p.113) must go through an authorised money-creation mechanism. Lengnick's Java source is available on request (fn 10, p.104) and would settle the open cost question better than a clean-room rewrite. The protocol's mapping table will list rules with no ticket yet: profit pro rata to money, the χ buffer, the emergency wage cut, reservation wages.
