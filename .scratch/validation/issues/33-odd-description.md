# 33: ODD+D description generated from the manifest

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 26
**SRS:** 2.2, 7.2, 15.1, 15.2, 16, 17.1
**Test seams:** `describe_model` and the catalogue in `crates/model/tests/`; the editor's display in Playwright (Master's proposal: confirm at delivery)
**Test command:** `cargo test`, then `npm run test:browser`

## Goal

Every module declares SRS 7.2's fields (inputs, outputs, constraints, information used, randomness streams, failure behaviour) and a one-paragraph rule statement with a source. `describe_model` then writes an ODD+D description in Markdown, in the order of Grimm et al. 2020 and Müller et al. 2013. The manifest gains an optional `purpose`. This makes the declared-absent design pay off for readers and reviewers.

## Acceptance criteria

- [ ] A catalogue test fails if any module lacks a declared field.
- [ ] The description of each example mentions every type, property with unit, module with version and parameter values, phase, process order, starting group and declared-absent category; a test checks this against the manifest.
- [ ] Any design concept no module supplies says "not modelled", for example "Prediction: not modelled".
- [ ] The output is deterministic.
- [ ] Generated descriptions live in `docs/models/`, and the check fails if they are stale.
- [ ] The browser editor can show and save the description.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
