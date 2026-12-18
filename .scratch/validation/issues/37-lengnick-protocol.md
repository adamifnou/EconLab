# 37: Docking protocol: Lengnick 2013, pre-registered

**Status:** needs-info
**Level:** Light
**Blocked by:** none
**SRS:** 7.2, 7.3, 9.2, 9.3, 17.3
**Test seams:** none
**Test command:** none (document)

## Goal

Transcribe Lengnick, M. (2013), "Agent-based macroeconomics: a baseline model", *Journal of Economic Behavior & Organization*, into `docs/docking/lengnick-2013.md`, before designing tickets 38–41, so each behaviour has a published source and docking validates the general modules.

**Needs the user:** a copy, saved as `docs/docking/sources/lengnick-2013.pdf`, of the paper. The economist's recall, unchecked:

- households keep about 7 trading-partner firms and switch to a cheaper one with some probability;
- firms hire and fire by an inventory band, and set prices inside a marginal-cost band, changing them with probability θ;
- wages respond to unfilled vacancies; reservation wages fall while unemployed;
- consumption is min((m/P)^α, m/P) with α ≈ 0.9; months have 21 days; about 1,000 households and 100 firms;
- reported: small endogenous fluctuations, a Phillips curve and a Beveridge curve.

## Acceptance criteria

- [ ] Rules, values, timing and results are transcribed with citations, and the economist reviewer confirms them.
- [ ] A mapping table sends each Lengnick rule to an EconLab module and parameter.
- [ ] The protocol pre-registers the statistics. Example: the slope of the Phillips curve is negative in at least 95% of seeds after burn-in; vacancies and unemployment are negatively correlated.
- [ ] Every non-integer function has a fixed-point plan: f64 `powf` is not guaranteed bit-identical across platforms, which would break ADR 0002.

## Decisions

1. Docking target approved by the user (2026-12-18).
2. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
