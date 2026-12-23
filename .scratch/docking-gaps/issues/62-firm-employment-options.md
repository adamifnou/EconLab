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
- [ ] A marked worker who quits: L* falls by 1 at once, vacancies stay at 0, and nothing changes at the next period's start.
- [ ] With θ = 3/4, the share of called-for price changes adopted is 0.75 within a binomial interval. With θ = 1, the result matches ticket 39.
- [ ] Defaults leave ticket 39's fixtures unchanged. Runs are deterministic, and checkpoint-then-resume holds across a pending fire.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 items 4 and 6 (2026-12-20), on the user's request. Kept apart from ticket 39, so that 39 stays the general rule.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. **Order against ticket 61** (economist review of 61, 2026-12-24). `vacancy_wage` runs in phase `planning` on each period's first tick and reads the vacancies left at the end of the last period (protocol N2). Processes in one phase run in manifest order, so a hire decision in the same tick must come after it. Add a test: a vacancy opened at the start of a period does not raise that period's wage. The real wage-direction test, where wages rise until vacancies fill, belongs here or in the docking run.
4. Audit (economist and reviewer, 2026-12-24; approved by the user). The full first-tick order is in ticket 40's decision. The S4 interaction with `employment` is ticket 74.

## Progress
