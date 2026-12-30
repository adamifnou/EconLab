# 113: Why seed 18 of `varied-village` still collapses to wage 1

**Status:** needs-triage
**Level:** to set at triage (diagnosis first; any fix to a mechanism is Critical)
**Blocked by:** none
**SRS:** 4.3, 8.5, 17.2
**Test seams:** to agree at triage

## Goal

Find why `examples/varied-village.json` on seed 18 deflates to wage 1 within a year once newcomers start with ranged defaults (ticket 50), even with tickets 39, 41 and 70 resolved. Ticket 50 decision 3 expected 39 and 41, then 70, to stop this collapse. They did not.

## Evidence (2026-12-30)

- Branch `feature/50-varied-village-newcomer-defaults` (commit 13bc220) sets `household.wage` default Between {60, 90} and `bakery.price` Between {120, 180}.
- With it, `cargo test -p econlab-bench --test varied_village`: the newcomer test passes, but `the_varied_village_runs_a_year_with_agents_that_differ` fails on "all wages equal". Wages fall from about 75 to about 1 by day 180. At day 360, 996 households ask a wage of 3. With the old defaults (1), wages end at 45–51.
- By day 20, a new bakery has been founded and has closed.

## Questions for the economist

1. What drives it: the labour market serving the cheapest seller first, the wage adjustment rule, firm exits, or demand?
2. Is it specific to seed 18, or how often does it happen across seeds with each default? The 2026-12-20 count, 3 of 7 each way on seeds 1–6 and 18, was taken before 39, 41 and 70.
3. Is the collapse realistic behaviour, or a model defect that needs a ticket?

## Decisions

1. Raised by the Master on the user's decision (2026-12-30), after ticket 50's GREEN failed this test. Ticket 50 waits for it.
