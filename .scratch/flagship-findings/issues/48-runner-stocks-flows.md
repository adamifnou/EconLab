# 48: The experiment runner measures stocks and flows, and samples by window

**Status:** resolved
**Level:** Critical (raised: it reads every transaction and money change, and every published figure and direction test rests on it, as with ticket 32)
**Blocked by:** none
**SRS:** 4.6, 16.4, 16.5, 17.1, 17.3
**Test seams:** `Experiment::from_text` and `run_in_order` in `crates/experiment/tests/`; the command-line tool (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

The flagship study had to build its own driver (`docs/research/2026-12-19-flagship/probe/`), because the runner (`crates/experiment/src/run.rs`) can only count entities or take a distribution of a whole-number property, and records every tick (report §7.2–7.3). This ticket adds sampling, filters, stock, total and flow metrics. Rule and group overrides are split off into ticket 51, because separate manifests work today.

Design, settled:

- **Sampling.** An experiment field `every` (default 1). `days` must be a multiple of it, otherwise refused. Rows are written at ticks n, 2n, …
- **Filters.** `count` and `distribution` gain an optional `where`: {`property`, `at_least`?, `at_most`?}, a whole-number property of the same type, evaluated at the row's tick.
- **`stock`:** {`entity_type`, `resource`}. The total held by living entities of the type at the row's tick.
- **`total`:** {`entity_type`, `property`, `where`?, `over`}. The sum of a whole-number property. `over` is `end` (at the row's tick) or `sum` (summed over each tick of the window).
- **`flow`:** {`change`, `event`?, `resource`?, `property`?, `entity_type`?}, summed over the window from the event log. `change` is one of: added, removed, expired (holder type); transferred (receiver type); made (outputs of Transformed); increase (positive changes in a property on entities of the type); events (count of events). `event` filters by transaction kind.
- No code names a model property or event kind. Events are consumed every tick, so memory does not grow with the length of a run.

## Acceptance criteria

- [x] Every kind equals a hand table on a tiny fixture world, over two 3-tick windows.
- [x] Flagship model, seed 1, 360 days, `every` 30: the runner equals `docs/research/2026-12-19-flagship/results/base.csv.gz` (seed 1, ticks 30–360) exactly, with the definitions from `probe/src/main.rs`, on: labour_supplied, labour_hired, labour_unemployed, bread_made, bread_sold, bread_eaten, capital_built, capital_worn, wage_bill, sales_revenue, dividends_hh, foundings, closures, capital_state, bread_bakery, money_hh, money_state, unmet, need, unmet_noworker, need_noworker.
- [x] Existing experiment files give identical rows and summaries. The metadata records `every`.
- [x] Bad metrics are refused before any run. Output is deterministic and does not depend on run order.
- [x] The economist reviewer passes the metric definitions.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19). Period averages are needed because single-day snapshots are too noisy (report §4.6). Overrides are split off (ticket 51) to keep this ticket focused.

## Progress
- [x] B1 sampling: `every` (default 1) writes rows at ticks n, 2n, …; metadata records it.
- [x] B2 refusal: `every` 0 and `days` not a multiple of `every` are refused.
- [x] B3 `where` filter on count and distribution (inclusive bounds, validated like a distribution property).
- [x] B4 `stock`: checked sum of a resource over living entities of a type.
- [x] B5 `total` over `end` or `sum` (daily sums with `where` applied each day), checked i64.
- [x] B6 `flow` added/removed/expired from each tick's events, filtered by resource, holder type and event kind.
- [x] B7 `flow` transferred, filtered by receiver type and event.
- [x] B8 `flow` made: outputs of transformations only.
- [x] B9 `flow` increase: positive property changes on a type, falls ignored.
- [x] B10 `flow` events: count of events, optionally of one kind. Flows count only events of the current tick, so the tick-0 setup event (initial endowment, a stock) is outside every window.
- [x] B12 flagship: CLI run of the flagship model, seed 1, 360 days, every 30, equals base.csv.gz on all 21 metrics (passed on first run; kept as protection).
- [x] B11 refusals: bad stock, total, flow and where metrics are refused before any run (`where` only on count, distribution, total).
- [x] Review fix: a `where` with no bounds or `at_least` above `at_most` is refused (BadWhere).
- Reviews: reviewer and economist found nothing blocking; economist PASS on the metric definitions. Deferred findings (sent and used flows, event-name checks) filed as ticket 52. Fresh QA VERIFY: PASS.
