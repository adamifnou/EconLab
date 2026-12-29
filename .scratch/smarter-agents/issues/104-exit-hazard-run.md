# 104: Firm exit hazard by age (plan village run)

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 42, 103; scheduled after the EconLab build is finished (user, 2026-12-29)
**SRS:** 17.3
**Test seams:** the `hazard` measure in `crates/experiment/tests/patterns.rs`
**Test command:** `cargo test`

## Goal

Split from ticket 42 on the user's decision (2026-12-29). Run V from `docs/patterns/pre-registration.md`: the plan village, 100 seeds × 50 years. The run takes two hours or more, so it waits for the build to finish. Report pattern 5, the exit hazard by age, in `docs/patterns/` exactly as pre-registered.

## Acceptance criteria

- [ ] The age-band hazard with censoring has hand-worked tests, including the pre-registration's example.
- [ ] V runs unchanged, 100 seeds, one run at a time.
- [ ] `docs/patterns/` reports pattern 5 as observed, not observed or not measurable, with the number of seeds dropped.
- [ ] The economist reviewer passes the report against the pre-registration.

## Progress

## Comments
