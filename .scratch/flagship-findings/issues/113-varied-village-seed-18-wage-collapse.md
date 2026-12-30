# 113: Why seed 18 of `varied-village` still collapses to wage 1

**Status:** resolved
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
2. Triaged by the economist (2026-12-30). Closed as answered by this research, with the user's approval. The fixes are tickets 114 and 115.

## Answer

The economist ran a throwaway diagnostic on commit 13bc220 (2026-12-30).

1. **Cause.** A demand trap, finished off by a rounding artefact.
   - The example never turns on ticket 70's plan, so households buy only need plus reserve (`subsistence.rs:172`). A worker earns 8 × 75 = 600 a day and spends 3 × 150 = 450. On seed 18, bakery money falls from 441,760 to 9,515, and household money rises from 8,250 to 443,806.
   - The rule that hires 125% after a sell-out (`business.rs:224-232`) overbuilds. Capital grows from 750 to 999, and unsold bread from 55 to 11,566 loaves by day 140. Prices, revenue and hiring fall.
   - Sellers asking the same wage share demand pro rata (`share.rs:18`), so none sells all 8 hours and all cut. On days 140 and 150, all 1,000 households cut.
   - The step is floor(w × pct / 100), at least 1 (`market.rs:741-743`). Below a wage of 20, every percentage gives a step of 1, so wages move as one group and fall by 1 a day: 17 on day 140, 1 on day 160. That is why the test reports "all wages equal".
   - Cheapest-first service and firm exits are not the driver.
2. **Seeds 1–20** (the year test's "all wages equal" check):
   - New defaults: 5 of 20 fail (seeds 2, 5, 9, 18, 19).
   - Old defaults: 5 of 20 fail (seeds 4, 13, 14, 15, 16), and 9 of 20 end with a median wage of 6 or less.
   - Runs that survive still drift from 75 to 36–65. Ticket 50 does not raise the collapse rate.
3. **Verdict.** A model defect, not a finding. The fixes are ticket 114 (spending from the plan) and ticket 115 (step rounding).

