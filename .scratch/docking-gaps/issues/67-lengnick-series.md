# 67: Runner series for the Lengnick statistics

**Status:** resolved
**Level:** Critical (raised at triage: the pre-registered statistics depend on these series)
**Blocked by:** 56, 62, 63, 77
**SRS:** 17.3, 9.5
**Test seams:** `crates/experiment` (runner metrics)
**Test command:** `cargo test`

## Goal

P1–P5 of the protocol (§7.1–7.5) need monthly series that the runner does not yet record: unemployed households (at the start and end of the month, A7), open vacancies after hiring decisions, the unweighted and sales-weighted price index (A7, S3), firm sizes for skewness (by demand, as in Fig 6, C4), the share of firms whose month-end price differs from their month-start price (N6), and relative unsatisfied demand (N7). Ticket 43 left these to "add in 43", which makes the largest ticket larger still. Found by the economist's ordering review (2026-12-20).

Add these as general runner metrics, named by entity type and property, never with Lengnick-specific names, measured once per period from the world, read-only, with floats only in derived statistics (ADR 0013). Ticket 43 then only runs and reports.

## Acceptance criteria

- [x] Each series has a fixture with values computed by hand: 3 households, 2 firms, 2 months.
- [x] The price-change share counts a firm that changed and changed back within the month as unchanged (N6).
- [x] Unsatisfied demand counts both stock-outs and the affordability cap (N7).
- [x] Metrics are read-only: a run with them equals a run without them.
- [x] Each metric is documented in the runner's description.

## Decisions

1. Drafted by the Master from the economist's ordering review (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20).
3. Audit (economist and reviewer, 2026-12-24; approved by the user). Values read inside the month (V_t, U_t^start, the start-of-month price) are ticket 77. Firm size is protocol item C5, not C4.

4. Delivery design (Master, 2026-12-26). Each series is built from runner metrics, ratios left to 43:
   - U_t^end, U_t^start: `count` of workers with a new `where` test `null: true` on `employer` and on 77's copy.
   - V_t: `total` of 77's `vacancies` copy, `over: end` (exists).
   - Unweighted index: `distribution` of firm `price`, its `mean` (exists). Sales-weighted index: `flow` `increase` of the firms' `money` property in sale events (money is a property, not a resource) over `flow` of goods transferred to households in them (exists).
   - Firm size by demand (C5): a new `values` kind, `{entity_type, property}`, whose value is the list of each kept entity's whole number in entity order, so 43 pools skewness over firms and months.
   - N6: `count` of firms with a new `where` test `differs_from: "<property>"` (price against 77's start-of-month copy) over the `count` of firms.
   - N7: `total` of the household plan property against the `flow` of goods transferred to households over the month (exists).
   A `where` sets exactly one of the bounds, `null` or `differs_from`. The metric kinds and `where` tests are documented on the runner's file format (`crates/experiment/src/experiment.rs`).

5. Review (reviewer and economist, 2026-12-26). Nothing blocking. Notes for 43 from the economist:
   - Firm size (C5/P4) must read the property holding the current month's requested total at month end (66's `sum`), not the lagged expectation, which holds last month's demand (and the initial value in month 1).
   - N7 as planned minus bought includes the remainder 63's stop threshold leaves unbought (up to 5% of a day's plan); the economist rules in 43 whether P1(c) and P8 count it.
   - Found by `qa` (G10): `adaptive_expectations` runs in `information`, before the market, so its `sum` read at month end covers the month's ticks shifted one day (the last day's asks fall into the next month). 43 states this lag or reads demand another way.
   - N7's inputs differ in units: the plan is in `plan_scale` sub-units, bought in inventory units, so unsatisfied = 1 - bought * plan_scale / sum of plans.

## Progress

- G1: a `where` with `null: true` (or `false`) keeps entities whose property is (or is not) null, of any declared type; U_t^end fixture (3 workers, 2 firms, 2 months) gives 1 then 0.
- G2: a `null` test decides alone, also on a whole-number property (non-null integers no longer pass).
- G3: U_t^start [3, 1] and V_t [2, 2] read from 77's copies, against month-end [1, 0] and [0, 1] (passed at once, kept as protection).
- G4: a `where` with `differs_from` keeps entities whose property differs from another on the same entity; N6 fixture: a firm whose price swung and came back counts as unchanged, giving 1 then 2 of 2 firms.
- G5: a `values` metric reports each kept entity's whole number as a list in entity order (C5 pools skewness from it); cross-seed summaries skip it like null.
- G6: price indices and N7 inputs over a month of sequential shopping (3 households, 2 bakeries, 2 months): unweighted 6.0 both months; sales-weighted 64/11 then 8; planned 18, bought 11 then 3, so unsatisfied 7 (4 stock-out, 3 affordability) then 15 (10, 5). Passed at once (existing kinds), kept as protection.
- G7: a run with every series metric records the same anchor rows and events as a run with one metric (seeds 1–3, both fixtures; passed at once).
- G8: refusals for malformed `where` (mixed or no test, undeclared properties) and `values` (unknown type or property, optional property, with another kind); passed at once.
- G9: every metric field of the runner's file format (`Metric` in `crates/experiment/src/experiment.rs`) is documented.
- G10 (review): C5 fixture reads each bakery's monthly asks (`values` of 66's `sum`, [20, 14] then [21, 0]); a `values` row's cross-seed summary has n 0; `values` on an optional whole number is refused as `OptionalProperty`. Passed at once.
- G11 (review): a `where` mixing tests is `BadWhere` before its properties are checked; `differs_from` between properties of different value types is `BadWhere`; `kept` decides by the kind of test first (refactor).
- Verify (fresh qa): all criteria met, no defects.
