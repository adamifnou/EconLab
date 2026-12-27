# 84: Helicopter drop for the Lengnick p6 and p7c runs

**Status:** needs-info
**Level:** Critical (money creation)
**Blocked by:** 43
**SRS:** 17.1, 17.3

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §7.6 (P6) multiplies all balances by 1 + x_i on the first day of month 1,001, with x_i drawn per run from U[0,1] in steps of 10⁻⁶ from the stream `helicopter`; base and shocked copies share the seed. §7.7 (P7) continues 125 runs from a `p7h` state with and without a 5% drop.

`issued_money` can create money in proportion (`scale_ppm`, `once`), but the Lengnick manifests list `fixed_money`, an experiment override cannot swap a module or add the issuer entity, and an override cannot vary x_i by run. So `experiments/p6.json` and `experiments/p7c.json` are not written.

## Acceptance criteria

- [ ] `p6` and `p7c` experiment files exist, generated, with the drop expressed in the engine (manifest variant with `issued_money` and an issuer, and a per-run x_i drawn from `helicopter`, or another route the triage picks).
- [ ] The drop multiplies every holder's balance by the run's 1 + x_i on the right tick, and the base copy is unchanged. Tested.
- [ ] Ticket 43's experiment-file test covers both labels.

## Comments

**Economist triage (2026-12-27, on the user's request):** Ready once these are in the ticket; Critical; blocked by 43. Route: a generated variant `ic1-helicopter.json` swaps `fixed_money` for `issued_money` {money, issuer `authority`, holder `household,firm`, amount 0, every month, at start, scale_ppm null} and appends the `authority` type (issued, destroyed) and one entity last, so no ids shift. Criterion: its series equals ic1's bit for bit for 12 months. p6: 50 generated files `experiments/p6/<i>.json`, seed `hash_text("lengnick-2013/p6/<i>")`, scenarios `base` and `drop` {scale_ppm x_i, once 21,001} (21,001 mod 21 = 1, the `at: start` offset), x_i = `hash_text(".../p6/<i>/helicopter")` mod 1,000,001; cost 160k months, not 110k. p7h moves to the variant; p7c is a generator function `p7c(tick)` with `once` = checkpoint tick + 1, scale 50,000, label `lengnick-2013/p7c`, 125 branches. **BLOCKING:** `econlab-experiment` cannot save a checkpoint at a tick or call `run_branches` (`main.rs` takes only a file): add both here. Test: a household with 100·10⁹ nanos at x = 123,457 ppm gains 12,345,700,000, a firm with 60·10⁹ gains 7,407,420,000; `issued` rises by exactly the sum, money equals `issued`, the base copy is unchanged. Seams: `lengnick.rs` and the generator; `npm run check`.
