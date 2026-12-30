# 115: Price and wage steps keep agents' percentages apart at low values

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** none
**SRS:** 4.3, 8.5, 17.2
**Test seams:** the `adjusting_prices` module through `step_days`, in `crates/mechanisms/tests/` (economist, 2026-12-30)
**Test command:** `cargo test`

## Goal

`adjusting_prices` moves a price by floor(price × percent / 100), and by at least 1 (`crates/mechanisms/src/market.rs:741-743`). Below a price of 20, every percentage from 1 to 10 gives a step of 1. Each agent's percentage then makes no difference: sellers merge into one group and move together. In ticket 113, seed 18 reached "all wages equal" this way. Round the step so that percentages still differ on average at low prices, for example by rounding up or down at random in proportion to the remainder.

## Acceptance criteria

- [ ] 1,000 sellers at a wage of 17, with percentages spread from 1 to 10 and 20% excess supply, do not all land on the same wage after one cut.
- [ ] The step's expected size is price × percent / 100 at every price, with no minimum: below 1 the step is 0 or 1. It is 0 when the percentage is 0. (Amended 2026-12-30, see Decisions 3.)
- [ ] Any randomness comes from the kernel's seeded source, so runs stay deterministic. Checkpoint, determinism and docking fixtures still hold, or are regenerated with the reason recorded here.
- [ ] The CI `fingerprint` job is green, or `fingerprint.txt` is updated as the docking README says, with the reason recorded here.

## Decisions

1. Raised from ticket 113's triage by the economist (2026-12-30); approved by the user.
2. Random rounding is the economist's example, not a requirement. The `reviewer` and `economist` judge the chosen rounding.

3. Criterion 2 amended by the user (2026-12-30): the minimum step of 1 is dropped. Below a step of 1 it made every step exactly 1, so sellers merged again under a price of about 10; in the varied village all wages fell to 1 and both bakeries ended on one price. Random rounding already keeps prices from sticking, which was the minimum's purpose. Side effect: a seller at price 1 with a 1% step rises about one day in 100; ticket 50's newcomer defaults address that.

## Progress
- Step rounds down, plus 1 with the chance of the leftover fraction, from the `reprice` stream; at least 1 above 0%, 0 at 0% (minimum later dropped, see below). Tests: `adjusting_prices_rounding.rs`; exact-step tests in `adjusting_prices.rs` loosened to the two whole numbers around the step.
- Regenerated, because they pinned results of the old floor step: `tests/fixtures/{growth,varied}-village-day-20.json`, `crates/experiment/tests/flagship-*-seed1.csv`, the day-1 table in `adjusting_prices_village.rs`, `crates/bench/tests/summary.rs` and the example in `docs/creating-worlds.md`. Checkpoint and determinism fixtures held at this stage (the checkpoint run-on was regenerated later, see below).
- Review round 1: each seller's draw is keyed to the seller (`for_entity`, SRS 17.2), so a seller's rounding does not depend on the others; test in `adjusting_prices_rounding.rs`.
- Criterion 2 amended: no minimum step; below a step of 1 the step is 0 or 1. Test in `adjusting_prices_rounding.rs`. The varied-village year test (`crates/bench/tests/varied_village.rs`) failed with the minimum ("all prices equal") and passes without it.
- Pinned results regenerated again for the final rule, since the agents no longer move in lockstep: the day-20 and day-30 village summaries, the flagship CSVs, the `docs/creating-worlds.md` example, and `village.events`/`village.final` in `checkpoint_compat` (the ticket-16 `village.checkpoint` still loads unchanged; a step of 0 can now leave a day without a `reprice` event). Determinism tests hold unchanged.
- Fingerprint: the docked Lengnick model does not use `adjusting_prices` (`tools/docking/lengnick/generate.ts`), so `fingerprint.txt` is unaffected.
