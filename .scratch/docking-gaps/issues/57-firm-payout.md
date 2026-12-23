# 57: Firm payout: a cash buffer, profit pooled and shared in proportion to money

**Status:** ready-for-agent
**Level:** Critical (money)
**Blocked by:** 56
**SRS:** 6.1, 8.5, 7.2
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's firms keep a buffer of χ = 0.1 of the wage bill after paying wages. They pay the rest out as profit. All profit goes into one pool, shared among households in proportion to their money (p.109, fn 22; protocol A9). `business` pays out to a single owner (`business.rs`), so it cannot express this.

Build an opt-in `payout` rule, run at the end of the period after `employment` pays wages:

- **Buffer.** buffer = ⌊χ_ppm · w_f · l_f / 10⁶⌋, with χ a parameter (default: no buffer).
- **Profit.** Each firm pays out max(0, m_f − buffer). A firm with less than its buffer pays nothing.
- **Pool.** Profits go to holders of a named type in proportion to their money after wages. The split uses `share::split`, so remainders go by keyed draw, never to the lowest index (protocol §8.5). If total money is 0, nothing is paid and profit stays in the firms.
- **Alternative**, so the mechanism is general: shares in proportion to a named property, for example equity held, instead of money. Lengnick uses money.

## Acceptance criteria

- [ ] Firm holding 200 after paying 2 workers a wage of 60, χ = 10%: buffer 12, payout 188. Households with money 100 and 300 get 47 and 141.
- [ ] A firm below its buffer pays nothing. If total household money is 0, nothing is paid.
- [ ] The total paid equals the pool exactly. Remainders are spread by the stream `payout`: over many seeds, each household's rounding gain averages zero, within a binomial interval.
- [ ] Money is conserved and runs are deterministic.
- [ ] Without the module, existing fixtures are unchanged. The description is complete.

## Decisions

1. Drafted by the Master from `docs/docking/lengnick-2013.md` §5 item 1 (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20), after two rounds of changes.
3. `payout` and `employment` both run in `settlement`; payout follows wages only because the manifest lists it after `employment`. Install cannot see other modules, so this is documented in the description, not guarded (review, 2026-12-23).

## Progress

- [x] Worked example: buffer from the wage bill, profit pooled and split by money (`payout.rs`).
- [x] Edges, fair remainders over seeds, conservation and determinism (protection tests).
- [x] Optional `weight`: shares follow a named holder property instead of money.
- [x] `at = start` refused: profit follows the wage payment.
- [x] Review: buffer overflow stops the run with an error; source cites Lengnick eq 15 and fn 22; refusal and inactive-entity protection tests.
