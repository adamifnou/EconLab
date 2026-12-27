# 84: Helicopter drop for the Lengnick p6 and p7c runs

**Status:** needs-triage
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
