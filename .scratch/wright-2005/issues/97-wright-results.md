# 97: Wright 2005 results, comparison and report

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 96
**SRS:** 17.3
**Test seams:** none (a run and a report)
**Test command:** one run of `econlab-experiment` on the Wright file, alone (heavy)

## Goal

Run 94's pre-registered experiment once and grade each statistic by its test. Write `docs/docking/wright-2005-results.md`: every statistic with the paper's value, the engine's value, the test and the verdict, then the sensitivity runs. No change to the rules after seeing the results except by a dated amendment, reported as such.

## Acceptance criteria

- [ ] The full experiment is run once, alone, as 94 specifies.
- [ ] Each pre-registered statistic is graded by its test, with no new judgement on the bands.
- [ ] Sensitivity runs are reported beside the main result.
- [ ] The economist signs off on the report.

## Comments

**Economist triage (2026-12-28):** Ready-for-agent, Standard. The paper reports one run, so each statistic is graded by whether the paper's value falls inside the engine's pre-registered seed band, not by equality of means. Report the recession slope and mean separately (the paper is inconsistent, see 94). Report the expected failure on growth-σ-vs-size as a match if it also fails here. Run time grows with N per hire draw (about 6M activations per 500-year seed); use prefix sums of wealth.
