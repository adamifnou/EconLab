# 56: Employment: one employer per worker, daily labour, wages paid each period

**Status:** ready-for-agent
**Level:** Critical (it moves money and replaces the labour market)
**Blocked by:** none (`at: end` is today's offset 0)
**SRS:** 9.3, 6.1, 8.1, 12.1
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Labour today is sold daily at a posted price (`posted_prices`). There is no lasting job. Tickets 39 (hire and fire) and 40 (job search) assume one. SRS 9.3 requires employment contracts, job termination and unemployment, and labour as "a service over time". Lengnick needs a worker linked to one firm, working for it each day and paid at the end of each month (pp.105, 109). The protocol's mapping did not list this gap. The Master found it.

Build an opt-in `employment` module:

- **Link.** A worker's property `employer` holds the firm's id, or none. A firm's properties are `wage` (posted wage per period), `employees` (kept equal to its linked workers) and `vacancies` (written by hiring rules). Together these are the shared contract that tickets 39, 40, 58 and 61–65 read and write.
- **Labour.** Each tick, the module creates each employed worker's labour from its `hours` property and delivers it straight to the employer, by transfer, not by trade. It needs no `subsistence`, which Lengnick's households lack. Loading is refused alongside another module that supplies or trades the same labour resource for the worker type, such as `posted_prices` or `subsistence` labour.
- **Pay.** At the end of each period (`every`), each firm pays each worker ⌊w · ticks linked / ticks in period⌋. For a worker linked all period, as in Lengnick, that is the full wage. The remainder stays in the firm.
- **Records.** Per worker and period: the wage income received, and whether it had no employer on at least one working tick. Ticket 58 reads both.
- **Can't pay** (protocol A8). If the firm's money is below the wage bill, it pays ⌊m_f / l_f⌋ per worker, which may be 0. Its posted wage falls to the larger of that and 1. An option says whether the cut lasts (the default, A8) or holds for this period only (sensitivity run S4). The remainder, fewer than l_f units, stays in the firm. Each cut is an event carrying the old and the new wage.
- **Operations.** Other modules hire, fire and quit by writing `employer`, following ADR 0005. This module only checks that the link points to an active firm of the right type. A link to a closed firm is cut at the next tick.

Who hires, fires or searches is decided by tickets 39, 40, 62 and 65, not here.

## Acceptance criteria

- [ ] Two workers employed by a firm with wage 60 over a 21-tick month: the firm's labour rises by each worker's daily labour on each tick, and each worker gets 60 on tick 21 only.
- [ ] A firm with money 50, 2 workers and wage 60 pays 25 each. Its posted wage becomes 25, and a cut event is recorded. With money 1 and 2 workers, it pays 0 each and posts 1.
- [ ] A worker without an employer gets no wage and supplies no labour.
- [ ] A worker linked for 7 of 21 ticks at wage 60 gets 20.
- [ ] With the this-period-only option, the posted wage returns to 60 after the cut period.
- [ ] Loading with `posted_prices` trading the same labour resource is refused, naming both modules.
- [ ] A link to a closed firm is cut on the next tick.
- [ ] Money and labour are conserved and runs are deterministic. Checkpoint mid-month, then resume, matches an uninterrupted run.
- [ ] Without the module, existing fixtures are unchanged. The description states the rule, the information used and the constraints.

## Decisions

1. Drafted by the Master (2026-12-20), on the user's request. It came from checking `docs/docking/lengnick-2013.md` §5 against the code. The emergency wage cut (protocol item 2) is folded in, because it is the "can't pay" branch of paying wages.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.

3. Review round 1 (Master, 2026-12-23), on the reviewer's and economist's findings:
   - `at` = `start` is refused: pay must follow the period's last working tick.
   - A short firm pays each due scaled by m/bill and posts max(⌊w·m/bill⌋, 1). With every worker linked all period this is the ticket's ⌊m/l⌋; it never pays a part-period worker more than it is owed.
   - With `cut` = `period` the firm's `uncut_wage` (0 = none) holds the wage from before the cut; only a cut is undone, so wage rules (ticket 61) keep their changes.
   - Contract for tickets 39, 40, 62, 65: pay goes to the period-end employer for all linked ticks, and a worker unlinked before the period end is paid nothing for that period. Those tickets must move links with that in mind, or extend this module.
   - Conflicts are whole modules (`posted_prices`, `adjusting_prices`, `subsistence`), whatever resource they use: simpler than a per-resource check and enough for Lengnick.
   - Not taken: guarding against negative firm money; money is never negative today.
   - For ticket 61: after a period-only cut, the wage is restored in `planning` on the next period's first tick, so a wage rule must run after `planning` that tick or adjust `uncut_wage` while it is above 0.

## Progress
- [x] 1. Employed worker's hours of labour reach the employer each tick; unemployed supplies none.
- [x] 2. Wage paid on the period's last tick; `income` and `jobless` recorded; labour moves by transfer.
- [x] 3. Pro-rata pay for part of a period (test passed on arrival; kept).
- [x] 4. Can't pay: equal split of money, wage cut to max(split,1) in a `wage_cut` event.
- [x] 5. `cut` = "period" restores `usual_wage` on the next period's first tick.
- [x] 6. Firm `employees` kept equal to its linked workers.
- [x] 7. Links to closed firms or non-firms are cut at the next tick.
- [x] 8–9. Refusal beside posted_prices, conservation, determinism, mid-month checkpoint (guards; passed on arrival).
- [x] 10. Description covered by the catalogue-wide description tests.
- [x] Review fix A: `at` = "start" refused (pay must follow the period's last tick).
- [x] Review fix B: a short firm pays each due scaled by m/bill; wage cut to max(⌊w·m/bill⌋,1) (equals ⌊m/l⌋ when all are linked all period).
- [x] Review fix C: `uncut_wage` (0 = none) stores the pre-cut wage; only a cut is undone next period.
- [x] Review fix D: `jobless` checked at install. Refactor: money in set lists, checked arithmetic, description completed.
