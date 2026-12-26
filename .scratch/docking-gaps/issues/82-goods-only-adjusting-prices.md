# 82: adjusting_prices without its labour market, beside employment

**Status:** needs-triage
**Level:** Critical (money, transactions)
**Blocked by:** none
**SRS:** 3.2, 7.3, 9.2
**Test seams:** `adjusting_prices` and `employment` through install and `step_days` (Master's proposal; confirm at triage)
**Test command:** `cargo test`

## Goal

Ticket 43 cannot build the Lengnick manifest. Found at its delivery (2026-12-27):

1. `employment` (ticket 56: lasting jobs, monthly pay, emergency cut) and `adjusting_prices` (the only route to sequential daily shopping, ticket 63, and the monthly seller searches, 64 and 78) refuse each other: `Conflict { module: "adjusting_prices", with: "employment" }` (`employment.rs:18`, `adjusting_prices.rs:33`).
2. Removing the conflict is not enough. `adjusting_prices` also runs a daily labour market and reprices wages, and it requires a household `wage` (min 1) and `hiring`, `labour` and `wage_change`, so labour and wages would be handled twice.
3. `adjusting_prices` needs a `household_demand` provider. The spike used `random_need`; Lengnick's demand is `planned_spending`'s plan. The economist should settle how demand and consumption compose (which module eats, what `need` means when `visits` and `plan` drive purchases).

Add an opt-in to `adjusting_prices` that leaves labour and wages to other modules (it then prices, searches and trades goods only), and let `employment` install beside it in that mode only.

## Acceptance criteria

- [ ] With the option, `adjusting_prices` moves no labour and no wage money, changes no wage, and does not require the labour-market properties and parameters.
- [ ] With the option, `employment` installs beside `adjusting_prices`; without it the conflict stays.
- [ ] Money is conserved in a world running both.
- [ ] Without the option, existing manifests run bit-identically (their tests unchanged).
- [ ] The demand and consumption composition for Lengnick is decided by the economist and documented in `docs/creating-worlds.md`.

## Decisions

1. Drafted by the Master at ticket 43's delivery (2026-12-27); the user chose a separate ticket and to park 43.

## Progress

## Comments

The spike's generator is in `.scratch/validation/43-b2-attempt.patch` (apply to `tools/docking/lengnick/generate.ts` on branch `feature/43-lengnick-engine-inputs`). With `employment` dropped it installed and ran 63 ticks with money conserved, after adding a `consumption` phase, `random_need` as demand provider, household `wage` and firm `price` and `wage` with min 1.
