# 77: Series read inside a period

**Status:** ready-for-agent
**Level:** Critical (the pre-registered statistics depend on these series)
**Blocked by:** 39, 40
**SRS:** 9.3
**Test seams:** `snapshot` through `step_days` in `crates/mechanisms/tests/`; the runner read in `crates/experiment/tests/`
**Test command:** `cargo test`

## Goal

Ticket 67 reads the world once per period. Protocol A7 needs vacancies V_t after the month's hiring decisions and before search, paired with unemployed U_t^start at that moment. P5 (share of firms changing price) needs the price at the start of the month. Either a module snapshots these into properties, or the runner reads at a named phase.

## Acceptance criteria

- [ ] V_t = Σ vacancies copied after the hire decision and before search; U_t^start = active workers with `employer` null at that moment. Example: 3 firms each open 1 vacancy and search fills 2. V_t = 3, but the month-end reading is 1.
- [ ] `price` is copied before 39 runs on the first tick, so P5 (N6) compares the month-end price with it.
- [ ] A test shows the values differ from the month-end reading when hiring happens.

## Decisions

1. Raised by the economist's audit (2026-12-24), finding 5. Kept apart from 67 so 67 is not reopened.
2. Triaged and approved by the economist on the user's delegation (2026-12-24). Use a generic `snapshot` module, not a runner hook: it copies a property of a type into another property on a period's first tick. It is neutral and survives a checkpoint, and 67 reads the copies at month end. Its place within `planning` follows manifest order, as set by 40's first-tick order. Blocked by 39 and 40; 62 adds nothing V_t needs.

3. Delivery (user, 2026-12-26). **Snapshot is repeatable.** One entry copies one property, but A7 and P5 need three copies at two points of the first tick (firm `price` before `inventory_pricing`; firm `vacancies` and worker `employer` after it, before `job_search`), and a manifest refused a module listed twice. A module now says whether it is `repeatable`; only such a module may be listed more than once, each entry installing with its own parameters. `snapshot` is repeatable and names its process after its type and target, so two entries writing the same property are refused. Parameters: `type`, `from`, `to`, `every` and `at`, which, as in `inventory_pricing`, must be `start` (null and `end` are refused, keeping the catalogue rule that every periodic module has an optional `at`); it runs in phase `planning` on each period's first tick, the run's first included, for every active entity of the type. `from` and `to` have the same value type and `to` is writable; references copy as they are, null included.

## Progress

- G1: a module marked `repeatable` may be listed more than once, each entry installing with its own parameters; others are still refused as duplicates.
- G2: `snapshot` (repeatable, no category) copies `from` into `to` for every active entity of `type` on each period's first tick, in phase `planning`; `at` must be `start`.
- G3: acceptance example (3 vacancies opened, 2 filled): snapshots between the hire decision and search give V_t = 3 and U_t^start = 2 against month-end 1 and 0; passed at once (G2 is general), kept as protection.
- G4: a snapshot listed before `inventory_pricing` keeps the pre-decision price (passed at once); install refuses a `to` that cannot hold every value of `from`.
- G5: refusals (holding, `at`, duplicate target) and checkpoint survival; all passed at once, kept as protection.
- G6: an experiment's month-end totals read Σ `vacancies_seen` = 3 against Σ `vacancies` = 1 (passed at once).
- G7 (review): `branch_changed` pairs the k-th entry of a repeated module with the k-th old entry.
- G8 (review): a scenario overriding a module listed more than once is refused (`ModuleListedTwice`).
- G9 (review): tests for every `holds` arm, the immutable-target and bad-`every` refusals, and `repeatable` in the catalogue JSON; passed at once (a flipped upper-bound check fails them).
- G10 (verify): only entities active on the first tick are copied (passed at once).
