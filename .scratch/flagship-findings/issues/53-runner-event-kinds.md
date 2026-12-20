# 53: Modules declare their event kinds, and the runner checks event names

**Status:** resolved
**Level:** Standard (checking only: no economic definition changes, no kernel change)
**Blocked by:** none (deliver after 52: both touch the flow checks in `crates/experiment/src/`)
**SRS:** 16.5, 15.3, 16.4
**Test seams:** `Model::start` and a new `Model::event_kinds` in `crates/model/tests/` and `crates/mechanisms/tests/`; `Experiment::from_text` in `crates/experiment/tests/` (economist, 2026-12-20)
**Test command:** `cargo test`

## Goal

Split from ticket 52, item 3 (reviewer, ticket 48). A flow's `event` is matched as text, so a misspelt name (`"consme"`) is accepted and records 0 for the whole run. That goes against "bad metrics are refused before any run" (the shortcut is noted at `crates/experiment/src/run.rs:222`). Nothing lists the event kinds a model records: modules name them as string literals at their `begin` calls.

Design, settled:

- **Declaring.** At install, a module declares through a `Setup` method each event kind it can record, under any of its parameters.
  - Every scenario of an experiment therefore has the same kinds.
  - This is not a new `Module` field. A field would change about 40 `Module` literals in tests. Also, `posted_prices` and `adjusting_prices` record through shared code in `market.rs`, which is where their declaration belongs.
- **Listing.** `Model::event_kinds()` returns the sorted, unique kinds declared by the manifest's modules, plus the model's own (`setup`, `rules`) and the kernel's (`expire`). The kernel is unchanged.
- **Checking.** `Experiment::from_text` already starts a model for each scenario. It refuses a flow whose `event` is not among those models' kinds. The error names the metric, the unknown kind and the known kinds.
- **No run-time policing.** The model does not check kinds while running; a coverage test guards the catalogue. An out-of-date declaration then fails loudly, as a wrong refusal, never as a silent 0.

Kinds recorded today, read from the `begin` calls (2026-12-20):

| source | kinds |
|---|---|
| kernel | expire |
| model | setup (tick 0), rules |
| subsistence | work, consume |
| recipe, materials_recipe | produce |
| administrative_allocation | assign, allocate |
| fixed_money | none |
| posted_prices, adjusting_prices | hire, sell; reprice where sellers set their own price (`market.rs:141`) |
| issued_money | issue, withdraw |
| population | settle (tick 0), count, leave, death, birth |
| business | plan, build, found, wear, pay, close |
| random_need | draw need; work, consume (corrected at delivery, 2026-12-21: it runs subsistence's processes and conflicts with subsistence) |
| adaptive_expectations | update expectations |
| double_auction | open, close, cap, trade (added at delivery, 2026-12-21: the table above missed it) |

## Acceptance criteria

- [ ] Each catalogue module declares exactly the kinds in the table. `Model::event_kinds()` on `tests/trade-village.json` returns `allocate, assign, consume, expire, produce, rules, setup, work`.
- [ ] Coverage: each of `examples/*.json` run for 60 days, and the flagship model run for 360 days (seed 1), records only kinds that its `Model::event_kinds()` lists.
- [ ] On `tests/trade-village.json`, a flow with `"event": "consme"` is refused before any run, and the error lists `consume`. `"event": "consume"` and `"event": "expire"` are accepted.
- [ ] The shortcut comment at `crates/experiment/src/run.rs:222` is removed.
- [ ] Existing experiment files and tests, including the flagship check, give identical output.

## Decisions

1. Split by the economist from ticket 52, item 3, during triage (2026-12-20).
2. Triaged and approved by the economist on the user's delegation (2026-12-20). Reason: a silent 0 in a published flow is a measurement error the runner promises to refuse; the fix needs a new model-crate interface and touches every module, so it is its own ticket at Standard level.
3. `setup` and `settle` are valid kinds although they are recorded only at tick 0, so a flow on either is always 0 (ticket 48, B10). They are not refused.
4. Priority: right after 52.
5. Delivered before 52 at the user's request (2026-12-21). `double_auction` is in the catalogue but missed the table; it declares the kinds its `begin` calls record. `random_need` also records `work` and `consume` through `subsistence::install`, so it declares them; the table had missed that.
6. Review (reviewer, 2026-12-21): no blocking findings. Two minor ones are moved to ticket 72: the experiment's `events` list is still unchecked, and the per-module test cannot see a kind two modules of one fixture share.

## Progress
- [x] 1. `Setup::declare_events` and `Model::event_kinds` (sorted, unique, with `setup`, `rules`, `expire`).
- [x] 2. Each catalogue module declares its row; `posted_prices` and `adjusting_prices` through `market.rs`.
- [x] 2b. `random_need` declares `work` and `consume` too, through the shared `subsistence::install`.
- [x] 3. Coverage: examples (60 days) and the flagship (360 days, seed 1) record only listed kinds. Passed at once; seen failing with `work` undeclared.
- [x] 4. `Experiment::from_text` refuses a flow on an unknown event kind, naming the metric, the kind and the known kinds; shortcut comment removed.
