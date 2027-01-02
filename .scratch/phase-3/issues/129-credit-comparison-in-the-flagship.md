# 129: Credit comparison in the flagship village (pre-registered run)

**Status:** needs-triage
**Level:** Critical (a published comparison)
**Blocked by:** 124, and a bank that survives the first-year collapse (see 128; 126 and 127 may bear on recovery)
**SRS:** 17.1, 17.3, AC-13

## Goal

Run the pre-registered comparison of the flagship village with and without credit that 124 drafted, once credit can persist past the first-year collapse. Split from 124 by the user (2027-01-02, 124 decision 10).

## Why it waits

In 124's build, with the ticket's lender parameters, the lender lends its whole room (312,500) in month 1. Bakeries close only at 0 money (`close_below` 1, no liquidation) and collateral only caps lending, so closures pay nothing and about 230,000 is written off in seed 1. Equity falls to about −213,000, room stays 0, and the lender never lends again. 110's resolution pays 0 by construction while `close_below` is 1 and there is no liquidation. The written-off deposits are never destroyed: about 230,000, roughly +50% on the 450,000 starting money. Over years 10–30 the comparison would measure a year-1 money injection plus a dead bank, not credit (economist, review of 124). Options named: recapitalisation (128), recovery at closure without liquidation, or lending that starts after the collapse. A larger `capital` only delays the same end.

## Disclosure to carry into the registration

Seed 1, credit (public owner), 360 days was run twice in 124's build verification (before and after the module-order fix) and its credit flows were seen. No month after 360 was simulated, so no H1/H2 outcome was seen. Any design or parameter change for this run is informed by that look.

## Changes the registration needs (economist, review of 124)

- Replace "the number of seeds in which no loan was ever granted" with months with loans > 0 in months 109–360 and the month lending stops.
- Note beside the 122 note that `wants` = `hiring` includes investment hours, so borrowed wage money does pay for capital building.
- With a private owner, household 0 also owns bakery 0 and collects both dividends.
- Granted ÷ asked uses 124's `asked` property. Requests are re-asked daily, as `lent` is re-drawn daily, so `lent` ÷ `asked` over a window is a daily fill rate, not the share of the shortfall financed; define it so in the report.
- The draft's descriptive list and its "pilot's outputs are not inspected" line must be rewritten before the commit.

## Registration draft (from 124, to be revised before commit)

Committed before any run; the pilot's outputs are not inspected.

- **Commit:** the build commit of part 1, hash recorded before running.
- **Scenarios:** base′ and credit (public owner), seeds 1–24, 10,800 days each, 30-day windows, with the probe. Base′ first, then credit, one at a time.
- **Timing pilot:** credit, seed 1, 360 days; only its time and the absence of errors are looked at. If the projected time for both scenarios is over 110 minutes, run seeds 1–12 instead (fallback registered now). Total under 2 hours (the user's rule until the build is done).
- **Validity, not findings.** Invalid if 44's check ever stops a run; if the probe's money, bread and capital identities are not 0 in every window; or if base′ does not reproduce `model.json`.
- **Statistics.** Per seed, the mean over years 10–30 (months 109–360). Paired difference credit − base′, mean over seeds with a 95% Student-t interval (df = n − 1). No end-of-run stocks or per-seed sign tests (path divergence, 46 decision 5).
- **Primary measures, direction only; no result is a pass or a fail.**
  - **H1, utilisation:** hours hired ÷ (8 × capital held by bakeries), summed over the period. Base was 4,220 / 5,381 = 0.78. Registered direction: **up**.
  - **H2, persistence:** monthly hunger per seed minus its own least-squares linear trend over months 109–360; autocorrelation r_k = Σ x_t·x_{t+k} / Σ x_t² at lags 1, 3, 6, 12 and 24; the same for unemployment. Base′ is recomputed with this method, because the flagship report's §4.3 values (0.09 / 0.17 / 0.15 / 0.11 / 0.06) come from no committed script. Registered direction: **up** at lags 1 and 12 (Delli Gatti et al. 2010).
  - "Up" if the interval's lower bound is above 0; "down" if its upper bound is below 0; otherwise "no detectable change".
- **Descriptive only:** hunger, unemployment, median wage and price; loans ÷ money stock, share of bakeries in arrears, granted ÷ asked, and whether capital room or collateral bound; interest and dividends per year, lender equity; closures per year and bakeries alive; stranded capital share at year 30, state money share and money Gini; months 1–12 of the collapse; the number of seeds in which no loan was ever granted (if credit never binds, the comparison is null by construction, and the report says so).

