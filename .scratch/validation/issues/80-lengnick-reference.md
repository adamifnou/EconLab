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

- Clean room: one fresh `qa` wrote `reference.ts` and `reference.test.ts`, test-first in nine steps, given only this ticket (with its economist comment), `docs/docking/lengnick-2013.md`, `package.json`, `tools/docking/lengnick/vitest.config.ts` and, for style only, `tools/docking/gode-sunder/reference.ts`. It was told not to open `crates/`, `ui/`, `docs/docking/lengnick-2013/`, other tickets, Rust files or the other files in `tools/docking/lengnick/`, and reported opening nothing else at every step.
- Generator (xoshiro128** seeded by splitmix32 per seed and stream) and IC-1 / IC-2 initial worlds, scaled by params H, F.
- Firm wage rule (eq 5, N2): sliding count of vacancy-free month ends; raise wins; step ⌊w·k/10⁶⌋, k ∈ [0, 19000].
- Hiring and firing (eqs 6–7, N1, N3, fn 18): target employment, strict bands 4i < d and i > d, fire marked at t and released at t+1, quits leave vacancies.
- Price rule (eqs 8–10, A1, A4): exact §8.7 bounds from the wage, ν step drawn then θ adoption as a whole percent.
- Seller search (§2.2, N5, N13, N14): price and quantity search in keyed random order (§8.9), draws ∝ employees with a counted uniform fallback when all weights are 0.
- Job search (§2.2, A3, N4): β visits without replacement, π for the satisfied, first acceptable vacancy; a marked worker who moves keeps the new job and the old firm still lowers its target.
- Consumption plan, daily buying, production (eqs 11–14, §8.2–8.3, A2, N7, N14): z^0.9 by f64 `Math.pow` (economist's note), Q16 plan split by §8.3 phase draw, affordability cap, stock-outs, n firms without replacement, 95% stop; firm demand, sales money and household shortfalls recorded.
- End of month (§2.4, A8, A9, fn 24): wages, buffer ⌊w·l/10⌋, one profit pool split by money after wages with exact cumulative rounding, emergency cuts recorded with sizes, ω update (κ = 10).
- `simulate()` (A10 order, §7 series): per month, release marked workers, roll d_old (from month 2) and reset demand and sales, snapshot prices, per firm wage → hire/fire → price, count V and U_start, seller search, job search, plan, 21 × (buy, produce), end of month, wage-rule month-end record. Records the ticket's series plus planned and bought goods, emergency cuts, fallbacks and sales money. Money conserved exactly every month from both starts.
- Review fix: `simulate` takes an optional start `world` and a `hook` at three points of the month; 12 tests pin each link of the A10 loop (each killed its matching mutation).
- Review fix: every rule setting (γ, θ, ψ_Price, ψ_Quant, β, π, n, κ, links) is in `Params` with the protocol default and reaches its rule through `simulate`; a household asks min(links, n) sellers a day (N10).

### Interpretations beyond the protocol

1. Generator: xoshiro128** seeded by splitmix32 from the seed and a stream name; `below(n)` by 53-bit rejection, no modulo bias. Streams `init` (starts) and `run` (everything else, in the order above).
2. IC-1 and IC-2 are both drawn per seed (worker shuffle, sellers; IC-2 values too).
3. Workers dealt round-robin from a keyed shuffle; when H/F is not whole the first H mod F firms get one extra. IC-2 leaves round(H/10) unemployed.
4. Start stock 36 goods and d_old 60 goods per worker, buffer ⌊w·l/10⌋: the protocol's values at 10 workers, scaled for other sizes.
5. IC-2 multipliers on a 10⁻⁶ grid, floored; price = ⌊w·21/(20·63000)⌋ × [0.9, 1.1]; household money uniform in whole nanos.
6. Each household links to min(links, F) distinct sellers.
7. Wage rule N2: a count of consecutive vacancy-free month ends; a no-change month draws nothing.
8. Hire stacks on carried-over vacancies (no cap of one, S5 covers that); a fire needs workers; the target drops when the marked link is released.
9. A marked worker who moves to another firm keeps the new job; the old firm still lowers its target at the next month start.
10. Price rule: step drawn before the θ adoption draw; θ, ψ and π are whole percents; mc uses the wage just set this month.
11. Price search: ψ draw, then a uniform linked slot, then an unlinked firm ∝ employees; the new link takes the old slot.
12. N5 fallback: if every candidate has zero employees, draw uniformly and count a fallback (counted even if the switch is then rejected).
13. Quantity search: pick a seller ∝ shortfall first, then the ψ draw; the replacement excludes the firm just dropped.
14. Job search: an employed household visits one uniformly random firm of all F, its own included; the unemployed take the first acceptable vacancy, not the best.
15. z^0.9 by f64 `Math.pow` (economist's note); the z < 1 cap is exact. Above 2²⁰ goods it throws.
16. Daily buying: the request is min(remaining want, ⌊m/p⌋); firm demand records that capped request (A2); money-limited shortfalls are not shortfalls (N14).
17. Production 3,000 milli-goods per worker per day after all households have bought.
18. A firm in an emergency cut pays no profit; a firm with no workers pays out all its money; with no household money, profit stays in the firms.
19. Profit pool split by cumulative rounding with one phase draw: exact sum, each share within 1 nano.
20. "Unemployed during the month" means no employer at month end; profit shares are not labour income for ω.
21. Month 1 keeps the initial d_old; d_old is the previous month's summed requests, no day shift.
22. Wage-rule memory records the vacancies after the month's job search.
23. Weighted price index is the unit value, sales money / goods sold (Σpq/Σq), unweighted when nothing sold (changed in review from sales-money weights). Output = 63,000 milli-goods × employed at month end.
24. The small-world sanity test's thresholds are the `qa`'s own guards, not protocol values.

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Critical, no blockers (37 resolved); must not wait on or see 43. Implement the protocol, not 43's deviations: keyed random sellers, search weight after the fire (l_f − 1), d_old = the month's asks without the one-day shift, IC-2 drawn per seed; the comparison then measures what the deviations cost. f64 for x^0.9 is acceptable; thresholds use §8.7's integer cross-multiplication. Also record planned and bought goods (N7), emergency cuts and sizes (fn 24), weighted-draw fallbacks (N5), sales money (S3). Keep the `vitest.config.ts` seam; `npm run test:lengnick` while iterating, `npm run check` once.

**Review (2026-12-27).** `economist`: PASS. `reviewer`: one blocking finding (the `simulate` wiring was untested: 20 single-line mutations of the month loop stayed green), six non-blocking. For ticket 81, the economist found, at paper size (seed 1, IC-1, months 150–300):
- **The protocol's rules don't settle near the paper.** Mean U_end is 14 (the paper's is about 8). Mean V is 4,689 (Fig 5 shows 20–85). The median share of firms changing price is 0.42 (the paper's is 0.09). 3.3% of firm-months have an emergency cut. 65% of firm-months have zero employees.
- **Cause:** the protocol's own rules, not a fault in the reference. Lasting A8 cuts, ω ratcheting up (fn 25) and §8.4's zero step below 53 nanos together make dead firms an absorbing state. The variants S1, S4 and S5 don't remove it.
- **Before 81's compute:** run the engine's `main/0` for about 150 months and compare zero-employee firms, V, the cut count and the wage minimum. Change the protocol only by dated amendment.
- **Zombie firms drag the unweighted index (A7) down.** It fell from 0.92 to 0.70 while the weighted index stayed near 1.03, so P2's ΔP_t is driven by firms that sell nothing. Report it next to S3.
- **Recorded differences from the engine:** IC-1 and IC-2 are drawn per seed here, but fixed by the engine (2026-12-27 amendment). An employed household's one visit can land on its own firm.

**VERIFY (2026-12-27, fresh `qa`): PASS.** Paper-size runs from both starts and 60 small fuzzed worlds held exact money conservation, no negative stock or balance, and safe integers throughout; every run was bit-identical on repeat. Notes for ticket 81:
- About 1% of recorded emergency cuts have `from == to == 1` nano. Those workers are paid 0, so count fn 24 cuts by size, not by `emergencyCuts.length`.
- IC-2's start stock and d_old scale with its 9 workers per firm (324 and 540 goods). The bands are unchanged; this is interpretation 4.
- Literal N1/N3 lets a firm's target fall below its staff now and then (3 firm-months in one run).
