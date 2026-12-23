# 59: Money creation in proportion to holdings

**Status:** resolved
**Level:** Critical (money)
**Blocked by:** none
**SRS:** 6.2, 6.1, 17.3
**Test seams:** `issued_money` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's neutrality and impulse experiments (pp.113–114; P6, P7) multiply every money balance, of households and firms alike, by 1 + x, once. Protocol A12 requires this to go through an authorised money-creation mechanism, never a direct write. `issued_money` creates money only in equal shares, and destroys it in proportion (`issued_money.rs`).

Add to `issued_money`:

- **Proportional creation.** A creation option that gives each holder ⌊m · x_ppm / 10⁶⌋, with x a parameter in parts per million. Truncated remainders are not created. The running total records the exact amount created, so the realised x is known (protocol §8.5).
- **Once.** An option to issue once, on a given tick, instead of every period.
- **Holders.** Holders may span several types, for example households and firms.

## Acceptance criteria

- [x] x = 500,000 ppm on balances 100, 7 and 0: the new balances are 150, 10 and 0, and the total records 53.
- [x] Issuing once on tick 22 changes balances on tick 22 only.
- [x] Holders of two types are both scaled.
- [x] The change in supply equals the recorded total, and runs are deterministic.
- [x] `issued_money` with no issue reproduces a `fixed_money` run exactly. The burn-in and the unshocked copies in P6 and P7 run under it.
- [x] Existing equal-share and destroy behaviour is unchanged. The description is updated.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 10 and A12 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. Interface, set by the Master at delivery (2026-12-23). The module stays version 1: the new parameters default to the old behaviour.
   - `scale_ppm`: whole, minimum 0, default null, which means 0 (a default of 0 would change how old checkpoints save, which `checkpoint_compat` forbids). At each policy run where it is above 0, every active holder gets ⌊m · scale_ppm / 10⁶⌋, computed in i128. It is one `issue` transaction, `issued` rises by the sum, and no random draw is used. A result past `i64::MAX` is a step error. Refused at install if both `amount` and `scale_ppm` are non-zero.
   - `once`: whole, minimum 1, default null. When set, the policy acts only on that tick. Refused at install if the policy does not run on that tick (given `every` and `at`).
   - `holder`: one type, or several separated by commas with no spaces (`household,firm`). Each must have the money property. Holders are taken type by type in the order given, each in id order, for both equal shares and proportional withdrawal. One type behaves exactly as before.

4. Economist review (2026-12-23), for the P6 and P7 setup: list every money-holding type in `holder`, or the realised x falls short; rounding down loses under 1 nano per holder, and the realised x is the recorded total.
## Progress
- Proportional creation by `scale_ppm` (default null, meaning 0): ⌊m·x/10⁶⌋ per holder, one issue event, `issued` rises by the sum.
- `once`: the policy acts on that tick only; a tick off the schedule is refused at install.
- `holder` lists several types separated by commas; each is checked at install and all are scaled or share equally.
- Install refuses `amount` with `scale_ppm`, and a holder type listed twice.
- Supply, determinism, overflow and the neutral run against `fixed_money` covered; description updated.
