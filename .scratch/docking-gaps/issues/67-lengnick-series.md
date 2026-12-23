# 67: Runner series for the Lengnick statistics

**Status:** ready-for-agent
**Level:** Critical (raised at triage: the pre-registered statistics depend on these series)
**Blocked by:** 56, 62, 63, 77
**SRS:** 17.3, 9.5
**Test seams:** `crates/experiment` (runner metrics)
**Test command:** `cargo test`

## Goal

P1–P5 of the protocol (§7.1–7.5) need monthly series that the runner does not yet record: unemployed households (at the start and end of the month, A7), open vacancies after hiring decisions, the unweighted and sales-weighted price index (A7, S3), firm sizes for skewness (by demand, as in Fig 6, C4), the share of firms whose month-end price differs from their month-start price (N6), and relative unsatisfied demand (N7). Ticket 43 left these to "add in 43", which makes the largest ticket larger still. Found by the economist's ordering review (2026-12-20).

Add these as general runner metrics, named by entity type and property, never with Lengnick-specific names, measured once per period from the world, read-only, with floats only in derived statistics (ADR 0013). Ticket 43 then only runs and reports.

## Acceptance criteria

- [ ] Each series has a fixture with values computed by hand: 3 households, 2 firms, 2 months.
- [ ] The price-change share counts a firm that changed and changed back within the month as unchanged (N6).
- [ ] Unsatisfied demand counts both stock-outs and the affordability cap (N7).
- [ ] Metrics are read-only: a run with them equals a run without them.
- [ ] Each metric is documented in the runner's description.

## Decisions

1. Drafted by the Master from the economist's ordering review (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20).
3. Audit (economist and reviewer, 2026-12-24; approved by the user). Values read inside the month (V_t, U_t^start, the start-of-month price) are ticket 77. Firm size is protocol item C5, not C4.

## Progress
