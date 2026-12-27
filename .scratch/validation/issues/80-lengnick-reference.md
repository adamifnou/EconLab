# 80: Lengnick clean-room reference

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 37
**SRS:** 17.1, 17.3
**Test seams:** `tools/docking/lengnick/reference.ts` and its vitest tests `reference.test.ts`
**Test command:** `npm run check`

## Goal

A clean-room TypeScript implementation of Lengnick (2013), written by a fresh `qa` from the protocol `docs/docking/lengnick-2013.md` and this ticket alone, as in ticket 36. It supplies ticket 81's distributional comparison. Split from ticket 43 (user, 2026-12-27).

## Acceptance criteria

- [ ] The record shows `qa` wrote it from the protocol and this ticket alone, without opening `crates/`, `ui/`, `docs/docking/lengnick-2013/` or other tickets.
- [ ] `simulate({ start: "ic1" | "ic2", seed, burnIn, months, params? })` returns one record per measured month with the series of protocol §7: unemployed households at month start and end, open vacancies after hiring, unweighted and sales-weighted price index, firm sizes, the share of firms whose price changed, relative unsatisfied demand, output, and money held by households and firms.
- [ ] Its own seeded generator, no dependencies. Whole-number arithmetic where §8 asks for it.
- [ ] Tests cover each rule of protocol §2 on a small world, and money conservation.
- [ ] Interpretations it had to choose beyond the protocol are listed in this ticket's Progress.

## Decisions

1. Split from ticket 43 by the user (2026-12-27).

## Progress

- Generator (xoshiro128** seeded by splitmix32 per seed and stream) and IC-1 / IC-2 initial worlds, scaled by params H, F.
- Firm wage rule (eq 5, N2): sliding count of vacancy-free month ends; raise wins; step ⌊w·k/10⁶⌋, k ∈ [0, 19000].
- Hiring and firing (eqs 6–7, N1, N3, fn 18): target employment, strict bands 4i < d and i > d, fire marked at t and released at t+1, quits leave vacancies.
- Price rule (eqs 8–10, A1, A4): exact §8.7 bounds from the wage, ν step drawn then θ adoption as a whole percent.
- Seller search (§2.2, N5, N13, N14): price and quantity search in keyed random order (§8.9), draws ∝ employees with a counted uniform fallback when all weights are 0.
- Job search (§2.2, A3, N4): β visits without replacement, π for the satisfied, first acceptable vacancy; a marked worker who moves keeps the new job and the old firm still lowers its target.
- Consumption plan, daily buying, production (eqs 11–14, §8.2–8.3, A2, N7, N14): z^0.9 by f64 `Math.pow` (economist's note), Q16 plan split by §8.3 phase draw, affordability cap, stock-outs, n firms without replacement, 95% stop; firm demand, sales money and household shortfalls recorded.
- End of month (§2.4, A8, A9, fn 24): wages, buffer ⌊w·l/10⌋, one profit pool split by money after wages with exact cumulative rounding, emergency cuts recorded with sizes, ω update (κ = 10).

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Critical, no blockers (37 resolved); must not wait on or see 43. Implement the protocol, not 43's deviations: keyed random sellers, search weight after the fire (l_f − 1), d_old = the month's asks without the one-day shift, IC-2 drawn per seed; the comparison then measures what the deviations cost. f64 for x^0.9 is acceptable; thresholds use §8.7's integer cross-multiplication. Also record planned and bought goods (N7), emergency cuts and sizes (fn 24), weighted-draw fallbacks (N5), sales money (S3). Keep the `vitest.config.ts` seam; `npm run test:lengnick` while iterating, `npm run check` once.
