# 33: ODD+D description generated from the manifest

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 26
**SRS:** 2.2, 7.2, 15.1, 15.2, 16, 17.1
**Test seams:** `describe_model` in `crates/model/tests/describe.rs`; the catalogue's declarations in `crates/mechanisms/tests/`; each example's description and the staleness of `docs/models/` in `crates/bench/tests/`; the editor's display and save in Playwright (agreed by the user at delivery, 2026-12-19)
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

2. Seams agreed by the user at delivery (2026-12-19). A `cargo test` regenerates each `docs/models/<example>.md` from `examples/<example>.json` and fails on any difference.
3. Shape (Master, at delivery): `Module` gains `description: Description`, with `inputs`, `outputs`, `constraints`, `information`, `randomness`, `failure`, `rule`, `source` and optional `concepts` (ODD+D design concept and text). `Manifest` gains `purpose: Option<String>`, left out of files when absent. `describe_model(&Model, &[Module]) -> String`.

Behaviours, in order:

1. Every catalogue module declares the SRS 7.2 fields, a rule and a source.
2. The manifest's optional purpose loads and saves.
3. `describe_model` writes the ODD+D sections in order, with the purpose.
4. Each example's description mentions every element the manifest names.
5. Design concepts no module supplies say "not modelled".
6. The description is deterministic.
7. `docs/models/` holds each example's description, and a test fails if one is stale.
8. The browser editor shows and saves the description.

## Progress
- Behaviour 1 done: `Description` on `Module`; all 12 catalogue modules declare it. Sources for fixed_money and adjusting_prices are loose: reviewer to check.
- Behaviour 2 done: `Manifest.purpose`, optional and left out of files when absent.
- Behaviour 3 done: `describe_model` writes the seven ODD sections in order, with the purpose.
- Behaviour 4 done: every example's description names its types, units, modules, parameters, phases, process order, groups and absent categories. `Model::processes` over a neutral kernel accessor.
- Behaviour 5 done: `Concept` and `Description.concepts`; section 4 lists the ten ODD+D concepts, unsupplied ones "not modelled". Concept choices per module for review (Sensing and Learning left undeclared).
- Behaviours 6 and 7 done: descriptions are deterministic (passed at once, kept as protection); `docs/models/` holds the four examples' descriptions, regenerated with `ECONLAB_WRITE_MODELS=1 cargo test -p econlab-bench --test description`.
- Behaviour 8 done: wasm `describe`; the editor shows the description and saves it as `<name>.md`.
- Review round 1: rules described (R1), sensing/background/observation consistent with section 7 and declarations corrected (R2), units, engine version and starting spreads/ranges in words (R3). Deferred: the editor starts the model twice per edit (check, then describe).
