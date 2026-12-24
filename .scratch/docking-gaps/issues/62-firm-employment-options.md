# 62: Options on ticket 39: employment target, firing lag, price-adoption probability

**Status:** ready-for-agent
**Level:** Critical (randomness, and it extends ticket 39's Critical module)
**Blocked by:** 39, 55, 56
**SRS:** 7.2, 8.4, 9.3
**Test seams:** ticket 39's module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Ticket 39 hires and fires on inventory bands, and lets infrequent repricing emerge from the band. Lengnick adds three details (p.107, fn 18; protocol N1, N3):

- **Employment target.** The firm keeps a target L*. A hire decision raises it by 1. Its vacancies are L* − l_f when positive, and unfilled vacancies carry over. A worker who quits leaves a vacancy. There is at most one hire or fire decision per period.
- **Firing lag.** A fire decision marks one worker by keyed draw. That worker still works and is paid this period. The link is cut at the start of the next period, before its decisions, and L* falls by 1.
- **Adoption probability θ.** When the band calls for a price change, the new price is adopted with probability θ (ticket 55 `chance`). The default θ = 1 keeps ticket 39's behaviour.

- **One vacancy** (sensitivity run S5): at most one open vacancy per firm; no carry-over beyond it.

L* starts at the firm's employees at the start of the run. If the marked worker quits before the cut, L* falls by 1 at once, so the quit opens no vacancy, and nothing more happens at the next period's start.

All options. Defaults reproduce ticket 39 exactly.

## Acceptance criteria

- [ ] Inventory below the band: L* rises by 1 and one vacancy opens. Unfilled, it remains open next period.
- [ ] A quit raises vacancies by 1.
- [ ] Inventory above the band: one worker is marked, paid at this period's end, and unlinked at the next period's start.
- [ ] Never more than one decision per firm per period.
- [ ] With the one-vacancy option, a second hire decision while one vacancy is open adds none.
- [ ] A marked worker who quits: L* falls by 1 at the next period's start, before anything reads L* or vacancies (Decision 5, refresh step 2), vacancies stay at 0, and nobody else is unlinked.
- [ ] With θ = 3/4, the share of called-for price changes adopted is 0.75 within a binomial interval. With θ = 1, the result matches ticket 39.
- [ ] Defaults leave ticket 39's fixtures unchanged. Runs are deterministic, and checkpoint-then-resume holds across a pending fire.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 items 4 and 6 (2026-12-20), on the user's request. Kept apart from ticket 39, so that 39 stays the general rule.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. **Order against ticket 61** (economist review of 61, 2026-12-24). `vacancy_wage` runs in phase `planning` on each period's first tick and reads the vacancies left at the end of the last period (protocol N2). Processes in one phase run in manifest order, so a hire decision in the same tick must come after it. Add a test: a vacancy opened at the start of a period does not raise that period's wage. The real wage-direction test, where wages rise until vacancies fill, belongs here or in the docking run.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). The full first-tick order is in ticket 40's decision. The S4 interaction with `employment` is ticket 74.

5. **Design** (Master, 2026-12-24). New optional parameters on `inventory_pricing`; each one left out keeps ticket 39's behaviour exactly.
   - `target`: the name of a writable whole-number firm property holding L*. Turns on the employment target.
   - `marked`: the name of a writable firm reference property. Turns on the firing lag; it may be used with or without `target`.
   - `one_vacancy`: a true-or-false flag, false unless set. Needs `target`.
   - `adopt_ppm`: θ in parts per million, from 0 to 1,000,000, default 1,000,000. Below 1,000,000, each called-for price change first draws `maths::chance(adopt_ppm, 1,000,000)` from a new stream `adopt`, keyed by the firm; if that is false, there is no step draw and the price stays. At 1,000,000 there is no draw.
   - **Refresh**: a second process, `inventory_pricing_refresh`, in phase `information` on the same period start. It runs before `vacancy_wage` and the hire decision, both in `planning`; this is the fire-cut slot in ticket 40 decision 2. In order, for each active firm, with l_f its active workers whose employer is the firm:
     1. On the run's first period start with `target`, set L* to l_f.
     2. With `marked` set to a worker: unlink that worker if it is still linked to the firm, lower L* by 1 (with `target`) and clear `marked`. A marked worker who has already left is not unlinked again, so its quit opens no vacancy. This is "L* falls by 1 at once": the first point after the quit at which anything reads L* or vacancies.
     3. With `target`, set vacancies to max(0, L* − l_f), at most 1 with `one_vacancy`. With `one_vacancy` and L* − l_f > 1, lower L* to l_f + 1, so there is no carry-over beyond one vacancy. Quits and unfilled vacancies are counted here.
   - **Decision** (the existing `planning` process). Below the band with `target`: unless `one_vacancy` is set and a vacancy is already open, raise L* by 1 and set vacancies to max(0, L* − l_f). Above the band with `marked`: set `marked` to the drawn worker instead of unlinking it. Above the band with `target` and no `marked`: unlink the drawn worker at once, as in ticket 39, and lower L* by 1 (economist review). With neither option, it behaves as in ticket 39.

## Progress
- B1: `target` starts at l_f on the first period start; a hire decision raises it by 1 and opens one vacancy.
- B2–B3: an unfilled vacancy carries over, and a quit opens a vacancy before `vacancy_wage` reads it (both tests passed at once).
- B4: `marked` gives the firing lag: the marked worker is paid this period and unlinked at the next start, with L* lowered by 1.
- B5–B6: a marked worker who quits opens no vacancy, and a firm makes at most one decision a period (both tests passed at once).
- B7: `one_vacancy` caps open vacancies at 1.
- B8: `adopt_ppm` (θ): a called-for price change is adopted with chance θ, with no draw at θ = 1.
- B9–B11: the order against `vacancy_wage`, determinism, resuming across a pending fire, and install refusals (all tests passed at once).

## Comments

**Master, 2026-12-24 (economist review of 62):** Two protocol questions are left open, and neither is a code defect:
1. A fire while vacancies are open leaves them open: L* and l_f both fall by 1. N1/N3 should record whether a fire closes an open vacancy before it cuts a worker. This may move P3 (Beveridge) and N12.
2. A quit's vacancy is counted only at the next period start, so search (ticket 40/65) cannot fill it in the month of the quit. If search should see it at once, it needs to read L* − l_f, not `vacancies`.
- Review fix: with `target` and no `marked`, an immediate fire lowers L* by 1.
