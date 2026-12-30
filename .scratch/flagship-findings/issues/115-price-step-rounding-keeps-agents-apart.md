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
- [ ] The step's expected size is price × percent / 100. It is still at least 1 when the percentage is above 0, and 0 when the percentage is 0.
- [ ] Any randomness comes from the kernel's seeded source, so runs stay deterministic. Checkpoint, determinism and docking fixtures still hold, or are regenerated with the reason recorded here.
- [ ] The CI `fingerprint` job is green, or `fingerprint.txt` is updated as the docking README says, with the reason recorded here.

## Decisions

1. Raised from ticket 113's triage by the economist (2026-12-30); approved by the user.
2. Random rounding is the economist's example, not a requirement. The `reviewer` and `economist` judge the chosen rounding.

## Progress
