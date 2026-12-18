# 24: A production recipe that uses materials

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none
**SRS:** 8.1, 8.3, 22 (Phase 2, "additional production functions"), AC-07
**ADRs:** 0003, 0005
**Test seams:** the module through `Model::start` and `step_days` in `crates/mechanisms/tests/` (or the module's existing test file), with small hand-built manifests.
**Test command:** `cargo test`

## Goal

A second production mechanism behind the same `production` interface: producers turn labour **and a material** into a good, e.g. 2 labour + 1 wheat → 1 bread. This meets AC-07.

## Why now

SRS 22 lists additional production functions for Phase 2, and AC-07 needs two production mechanisms through one interface. Today only `recipe` exists, which uses labour alone.

## The idea

A new module, `materials_recipe`, version 1. It provides `production` version 1, like `recipe`, so `business` and the allocation modules work with either.

Each day, in the production phase, each active producer makes as many whole batches as both inputs allow:

`batches = min(labour held / labour_per_batch, material held / material_per_batch)`

and transforms `batches × labour_per_batch` labour and `batches × material_per_batch` material into `batches × good_per_batch` good, in one transaction.

| Parameter | Type |
|---|---|
| producer | entity type |
| labour, material, good | resources, all different |
| labour_per_batch, material_per_batch, good_per_batch | whole numbers ≥ 1 |

## Design limits

- Whole numbers with checked arithmetic. Leftover labour and material stay with the producer.
- No resource is created: the transformation consumes exactly what it says (SRS 8.3).
- `recipe` and `materials_recipe` both provide `production`, so a manifest uses one or the other.

## Out of scope

- Moving the material between producers (a farm selling wheat to a bakery). That needs a business-to-business market, which belongs to Phase 3's advanced markets. In this ticket the material comes from starting stocks.
- Capital-limited, Cobb-Douglas or linear production.

## Acceptance criteria

- [ ] With enough labour but little material, output is limited by the material, and the reverse. Leftovers stay.
- [ ] A manifest with `materials_recipe` in place of `recipe` runs through `business` and an allocation module with no other change.
- [ ] The physical check passes every day: inputs used equal what the transformation records.
- [ ] Refusals: equal resources, a non-transformable input, a missing producer type.
- [ ] The economist reviewer passes it. `npm run check` passes.

## Decisions

1. Leontief recipe with materials (user, 2026-12-13).

## Progress
- Material-limited batches; leftover material stays (materials_recipe v1 module).
- Labour-limited batches; unused material stays, leftover labour expires; the transform records exactly the inputs used.
- Runs 30 days under `business` and `adjusting_prices` with `recipe` swapped out; wheat used equals the recorded inputs.
- Refusals: equal resources (all three pairs), non-transformable labour or material, missing producer type.
- The labour limit and the refusals were committed with the first feat before their tests. Each check, and the min, was later removed one at a time, and every removal failed a test (2026-12-18).
