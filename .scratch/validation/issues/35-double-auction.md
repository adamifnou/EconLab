# 35: `double_auction` module with zero-intelligence order rules

**Status:** resolved
**Level:** Critical
**Blocked by:** 34
**SRS:** 9.1, 9.2, 3.2, 5.2, 16.3, 17.2, AC-08
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`; `check:kernel-deps` (Master's proposal: confirm at delivery)
**Test command:** `cargo test`

## Goal

One tick is one trading period. Traders are drawn by keyed random. The order rule (`zi_constrained` or `zi_unconstrained`) is a market-profile stage (SRS 9.2), with price bounds as parameters. Units are a resource that moves from seller to buyer; payment goes through the money interface. Each trade is an event, and realised surplus is a property. Built exactly to ticket 34's protocol.

## Acceptance criteria

- [x] A worked 2×2 market matches a hand table.
- [x] ZI-C never trades at a loss over 10,000 periods, while ZI-U can.
- [x] Every order lies within its rule's range.
- [x] Units and money are conserved every tick.
- [x] Each trader's selection frequency lies within its 99.9% binomial interval.
- [x] Runs are deterministic.
- [x] It runs with no household or production modules; the kernel is unchanged.
- [x] The manifest can express the paper's schedules; an ADR decides how values per unit are represented.
- [x] The module's descriptor (ticket 33) is complete.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

2. Seams confirmed at delivery (2026-12-20) by the user's approval of the ticket (CLAUDE.md rule 2).
3. Shape (Master, at delivery). Module `double_auction`, version 1, category Allocation, provides `allocation` 1, requires `money` 1, no conflicts. Parameters:
   - `buyer`, `seller`: two different entity types.
   - `units`: a transferable resource.
   - `money`: the money property, on both types.
   - `limits`: an immutable text property on both types, values (buyers) or costs (sellers) in trading order, per ADR 0014.
   - `surplus`: a mutable whole-number property on both types, the trader's realised surplus in the current period.
   - `rule`: enumeration `zi_constrained` or `zi_unconstrained`, no default.
   - `lowest`, `highest`: price bounds, defaults 1 and 200; under `zi_constrained` every limit must lie inside them (under `zi_unconstrained` limits only score surplus).
   - `cap`: submissions per period, default 100,000.

   One process, every tick, phase `allocation`, runs one whole period (protocol section 7):
   - `open` transaction: each seller gains one unit of `units` per cost; every trader's `surplus` is set to 0.
   - Submissions: one trader drawn uniformly among those with units left (A4, stream `arrival`). Its order is drawn uniformly over its rule's range (A3, stream `orders`): ZI-C bids `lowest..=value`, asks `cost..=highest`; ZI-U both `lowest..=highest`. An order that does not improve the standing one is ignored (A2). A crossing trades at the standing order's price (A11) and clears both standing orders.
   - Each trade is one `trade` transaction: one unit to the buyer, the price in money to the seller, both `surplus` values raised.
   - The period ends when no feasible trade remains (ZI-C: no buyer's next value is at least any seller's next cost; ZI-U: one side has no units left) or at the cap.
   - Closing transaction removes every unit any trader holds. Its kind is `close`, or `cap` when the cap ended the period.
   - A buyer who cannot pay stops the run with an error; payment is never silently capped (economist's comment).

## Progress

Behaviours, in order:

1. A 2×2 ZI-U market with both bounds at 100 matches a hand table, with only `fixed_money` installed beside it.
2. A 2×2 ZI-C market where one pair alone can trade matches a hand table.
3. Units and money are conserved every tick, and units are re-endowed each period.
4. ZI-C never trades at a loss over 10,000 periods; ZI-U does.
5. Every trade price lies within its rule's range.
6. Each trader's selection frequency lies within its 99.9% binomial interval.
7. The paper's five markets load as manifests, and one ZI-U period realises the protocol's check (b) surplus.
8. Runs are deterministic.
9. A period ended by the cap is reported.
10. Bad configuration is refused at install.
11. A buyer who cannot pay stops the run.
12. A crossing trades at the standing price and an order must improve the standing one (A2, A11), from a hand-computed chain: P(price 2) = 1/3.

Done:

- Behaviour 1: the module is in the catalogue and a 2×2 ZI-U market at a fixed price of 100 matches the hand table.
- Behaviours 2–12: tests written after the module existed, so they passed at once. Master mutation-tested them: breaking the ZI-C range, the arrival draw, the close, the crossing price or the improvement rule each fails at least one test.
- Review: reviewer's one blocking finding (no test covered unsold seller units at close) fixed in tests; descriptor wording, checked arithmetic and a `shortcut:` note fixed in a refactor. Economist: nothing blocking; three notes carried to ticket 36. Fresh qa VERIFY passed every criterion. "Every order lies within its rule's range" is proven through trade prices, since orders that never trade are not events.

## Comments

**Economist, re-triage of ticket 34 against the paper (2026-12-19):** Give buyers enough money (at least 200 per unit) that payment never binds; otherwise the money interface quietly turns ZI-U into ZI-C. Take the trading rules (improvement rule A2, who submits next A4, period end A5) from ticket 34's protocol.
