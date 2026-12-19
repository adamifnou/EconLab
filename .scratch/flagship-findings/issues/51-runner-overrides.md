# 51: Experiment scenarios override rules and starting groups

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 48
**SRS:** 17.2, 17.3, 11
**Test seams:** `Experiment::from_text` and `run_in_order` in `crates/experiment/tests/` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

Split from ticket 48. Today a scenario can override module parameters only, so the flagship study needed a separate manifest for each rule scenario (`model-minwage-10.json`, `model-nohoard.json`; report §7.3). A scenario should be able to switch a declarative rule on or off, change its values, add a rule, and change a starting group's count or values, so one manifest serves every scenario.

## Acceptance criteria

- [ ] The flagship `nohoard`, `minwage10` and `minwage40` scenarios, written as overrides on `model.json`, give output identical to their separate manifests on the same seeds.
- [ ] An override naming an unknown rule, group or property is refused before any run.
- [ ] The output's metadata names each override, and the manifest hash reflects it.
- [ ] Output is deterministic.

## Decisions

1. Drafted by the Master on the economist's request during triage of ticket 48 (2026-12-19).

## Progress
