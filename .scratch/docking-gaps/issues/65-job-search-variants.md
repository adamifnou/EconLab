# 65: On-the-job search, and first-acceptable job acceptance

**Status:** resolved
**Level:** Critical (randomness, labour matching)
**Blocked by:** 40, 55, 56 (58 is needed for the docking only)
**SRS:** 9.3, 7.3
**Test seams:** ticket 40's labour search through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Ticket 40 lets the unemployed sample m vacancies and take the best wage at or above their reservation wage. Lengnick differs in two ways (p.107; protocol A3):

- **First acceptable.** The unemployed visit up to β random firms without replacement, and take the first vacancy whose wage is at least ω. A firm without a vacancy is a wasted visit. An option allows visits with replacement (sensitivity run S7). Add this as an acceptance option beside ticket 40's best-of-m. Neither is hard-coded.
- **On-the-job search.** An employed worker visits one random firm, with probability π if its wage is at least ω (satisfied) and with probability 1 if it is below ω. A satisfied worker moves only for a strictly higher wage. An unsatisfied worker moves for any wage at least ω. Moving cuts the old link and leaves a vacancy there (ticket 62), unless the worker was marked to be fired.

## Acceptance criteria

- [x] First acceptable: vacancies paying 50, 70 and 90 met in that order, with ω = 60, give the job paying 70. Best-of-m gives 90.
- [x] A satisfied worker with π = 1/10 searches in 10% of periods, within a binomial interval. An unsatisfied one searches every period.
- [x] A satisfied worker earning 60 refuses 60 and accepts 61. An unsatisfied worker earning 70 with ω = 80 refuses 75 and accepts 80 (A3).
- [x] Every move leaves one vacancy at the old firm, except a move by a worker marked to be fired (ticket 62).
- [x] Runs are deterministic. Without the options, ticket 40's fixtures are unchanged.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 9 and the mismatch on job acceptance (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). On-the-job search takes a job only at a visited firm with an open vacancy. The first-tick order is in ticket 40's decision.
4. **Design** (Master, 2026-12-25). New optional parameters on `job_search`; each one left out keeps ticket 40's behaviour exactly, with no new draws.
   - `accept`: text, `best` (default, ticket 40) or `first`. With `first`, `sample` is β: a jobless worker visits β distinct active firms in a keyed random order (stream `job_search`, keyed by the worker), counting firms with no vacancy, and takes the first with vacancies > 0 and wage ≥ ω.
   - `replacement`: true or false, false unless set; needs `accept = first`. The β visits are drawn uniformly with replacement.
   - `on_the_job_ppm`: π, a whole number from 0 to 1,000,000; absent = no on-the-job search. Each period, in the same keyed order as the jobless, each active employed worker with w its employer's wage: if w ≥ ω (satisfied) it searches with chance π (new stream `job_switch`, keyed by the worker); if w < ω it always searches, with no draw. A search visits one active firm drawn uniformly (stream `job_search`, keyed by the worker). The worker moves if that firm has vacancies > 0 and its wage is > w (satisfied) or ≥ ω (unsatisfied): its employer becomes that firm, whose vacancies fall by 1.
   - **The old firm's vacancy** is not written by `job_search`. The move lowers the old firm's workers, so ticket 62's refresh (`target`) opens the vacancy at the next period start; a marked worker's move opens none, because the refresh lowers L* for it (62, decision 5).

## Progress
- F1: `accept = first`: a jobless worker visits β firms in one keyed order (no-vacancy firms use a visit) and takes the first acceptable one; default best-of-m unchanged.
- F2: `replacement`: β visits drawn uniformly with replacement; refused without `accept = first`. A visit to a firm with no vacancy is wasted (test passed at once).
- O1: `on_the_job_ppm`: an employed worker visits one random firm (chance π if satisfied, always if not) and moves for a higher wage (satisfied) or one at least ω (unsatisfied), taking a vacancy.
- O2: π frequency (binomial, 99.9%), old-firm vacancy via 62 refresh (none when marked), determinism and checkpoint resume all passed at once; `on_the_job_ppm` above 1,000,000 is now refused.
- Review: economist nothing blocking; reviewer blocked on clippy in tests and an inaccurate rule sentence, both fixed. Fresh QA verified: 13 of 18 mutants killed, two exact-ω boundary survivors closed by new tests; the rest are equivalent or stream-only (`job_order` for `job_search`).
- Note for docking: a quit's vacancy opens only at the next period start (one-period lag), and an on-the-job visit can land on the own firm, so the effective rate is π·(F−1)/F.
