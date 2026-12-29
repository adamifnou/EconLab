# 84: Helicopter drop for the Lengnick p6 runs (variant, p6, p7h)

**Status:** resolved
**Level:** Critical (money creation)
**Blocked by:** none (43 resolved)
**SRS:** 6.2 (Institutions that issue money), 17.1, 17.3, AC-16
**Test seams:** `crates/experiment/tests/lengnick.rs` (the variant's equivalence, the drop, ticket 43's label test) and `tools/docking/lengnick/generate.ts` with its vitest (x_i, files). Iterate with `--test lengnick`.
**Test command:** `npm run check`
**Scope:** the variant, p6 and p7h. The checkpoint command line and p7c are ticket 98 (split with the user, 2026-12-29).

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §7.6 (P6) multiplies all balances by 1 + x_i on the first day of month 1,001, with x_i drawn per run from U[0,1] in steps of 10⁻⁶ from the stream `helicopter`; base and shocked copies share the seed. §7.7 (P7) continues 125 runs from a `p7h` state with and without a 5% drop.

`issued_money` can create money in proportion (`scale_ppm`, `once`), but the Lengnick manifests list `fixed_money`, an experiment override cannot swap a module or add the issuer entity, and an override cannot vary x_i by run. So `experiments/p6.json` and `experiments/p7c.json` are not written.

## Acceptance criteria

- [x] The generator writes `ic1-helicopter.json`: ic1 with `fixed_money` swapped for `issued_money` {property money, issuer `authority`, holder `household,firm`, amount 0, every month, at start, scale_ppm null, once null}, a new type `authority` (issued, destroyed) and one entity appended last, so no id shifts. Tested: under main/0's seed every series equals ic1's bit for bit for 12 months (252 days, every metric).
- [x] In the variant, at every row the total money equals authority `issued` minus `destroyed`, and `issued` starts at 1.06·10¹⁴ nanos (1,000 × 100·10⁹ + 100 × 60·10⁹).
- [x] The drop, tested on the variant with scale_ppm 123,457: a household holding 100·10⁹ nanos gains exactly 12,345,700,000; a firm holding 60·10⁹ gains 7,407,420,000; a balance of 999,999 gains 123,456 (rounded down). `issued` rises by exactly the sum of the gains. Every holder changes only on the `once` tick. The base copy, with the same seed, is unchanged on that tick.
- [x] p6 is 50 generated files `experiments/p6/<i>.json`, i = 0…49, each with one seed `hash_text("lengnick-2013/p6/<i>")` and 1,600 months. Scenarios `base` (no override) and `drop` {issued_money.scale_ppm = x_i, once = 21,001} (21,001 mod 21 = 1, the first day of month 1,001). x_i = `hash_text("lengnick-2013/p6/<i>/helicopter")` mod 1,000,001, matched by a Rust test for i = 0 and 49.
- [x] Every p6 file records authority `issued` (total, end) beside `cutAndMoneyMetrics`, so §7.6's Δm_i comes from the issue record.
- [x] `p7h` runs on `ic1-helicopter.json` (20 seeds, 1,600 months, metrics unchanged). The 120- and 7,000-month main/0 fingerprints are unchanged.
- [x] Ticket 43's label test covers `p6` (each of the 50 files) and the moved `p7h`. A 2-month short run of `p6/0`'s two scenarios finds the series.
- [x] Dated protocol amendment (Master writes it, user approves): §7.6 both copies run from tick 0 under the shared seed, which reaches the same state at tick 21,000 deterministically; cost 160k months, not 110k; x_i comes from the generator key above, not the kernel stream `helicopter`. §6.2: p7h starts from ic1-helicopter.
- [x] The README Deviations line for p6 and p7c is updated (p6 done, p7c moves to 98), and the §7.11 cost is updated.

## Comments

**Economist triage (2026-12-27, on the user's request):** Ready once these are in the ticket; Critical; blocked by 43. Route: a generated variant `ic1-helicopter.json` swaps `fixed_money` for `issued_money` {money, issuer `authority`, holder `household,firm`, amount 0, every month, at start, scale_ppm null} and appends the `authority` type (issued, destroyed) and one entity last, so no ids shift. Criterion: its series equals ic1's bit for bit for 12 months. p6: 50 generated files `experiments/p6/<i>.json`, seed `hash_text("lengnick-2013/p6/<i>")`, scenarios `base` and `drop` {scale_ppm x_i, once 21,001} (21,001 mod 21 = 1, the `at: start` offset), x_i = `hash_text(".../p6/<i>/helicopter")` mod 1,000,001; cost 160k months, not 110k. p7h moves to the variant; p7c is a generator function `p7c(tick)` with `once` = checkpoint tick + 1, scale 50,000, label `lengnick-2013/p7c`, 125 branches. **BLOCKING:** `econlab-experiment` cannot save a checkpoint at a tick or call `run_branches` (`main.rs` takes only a file): add both here. Test: a household with 100·10⁹ nanos at x = 123,457 ppm gains 12,345,700,000, a firm with 60·10⁹ gains 7,407,420,000; `issued` rises by exactly the sum, money equals `issued`, the base copy is unchanged. Seams: `lengnick.rs` and the generator; `npm run check`.

**Economist re-triage (2026-12-29, on the user's request; route approved by the user the same day):** The 2026-12-27 route still fits the code; nothing of it is built. `main.rs` still takes one file; `run_branches` exists but no command line calls it; `p7h.json` still points at `ic1.json`. The engine is ready: `issued_money` has `scale_ppm` and `once`, uses i128, draws nothing, and its `supply` invariant holds; `branch_changed` reinstalls on day 0 then restores the saved state, so "issued must start at 0" does not refuse a branch. Split, approved by the user: this ticket keeps the variant, p6 and p7h; the checkpoint command line and p7c go to 98. Cost at 0.077 s a month (after ticket 90): P6 50 × 2 × 1,600 = 160k months, about 3.4 h.

## Progress

- [x] 1. `ic1-helicopter.json` generated (`ic1Helicopter()`): `issued_money` in `fixed_money`'s place, `Institutions` no longer absent, `authority` type and one entity last (no values: the module records IC-1's money as `issued` on install). Equals ic1 bit for bit over 12 months of main/0.
- [x] 2. On the variant, money = authority `issued` − `destroyed` at every row; `issued` starts at 1.06·10¹⁴ (passed at once: engine feature; kept as protection).
- [x] 3. The drop at scale 123,457 ppm: 100·10⁹ gains 12,345,700,000, 60·10⁹ gains 7,407,420,000, 999,999 gains 123,456; `issued` rises by the sum; only on the `once` tick; base issues nothing (passed at once; kept).
- [x] 4. `experiments/p6/<i>.json`, i = 0…49: one seed `p6/<i>`, 1,600 months, `base` and `drop` {scale_ppm x_i, once 21,001}, x_i from the generator key (Rust check at i = 0, 49: x_0 = 145,873), authority `issued` recorded.
- [x] 5. p7h starts from ic1-helicopter (one-line manifest change); ticket 43's label test covers p6/0 (2-month run of base and drop) and a new test covers all 50 p6 files.
- [x] 6. Review (reviewer, economist: no blockers; 5 minor fixed), fresh QA verify passed; protocol amendment 2026-12-29 approved by the user and appended.
