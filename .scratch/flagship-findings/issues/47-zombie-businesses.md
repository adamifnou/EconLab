# 47: A business that cannot afford one hour of labour closes

**Status:** resolved
**Level:** Critical (raised: it decides when money and capital change hands, and lets `business` read other agents' posted wages)
**Blocked by:** none
**SRS:** 8.5, 6.5, 7.3, AC-19
**Test seams:** `business` through `step_days` in `crates/mechanisms/tests/` (economist, 2026-12-19)
**Test command:** `cargo test`

## Goal

`business` closes only when its money falls below `close_below` (`business.rs:247`), but hiring needs money of at least one hour's wage. Between the two, a business neither hires nor closes. Under a minimum wage in the flagship model the only bakery held 8 money against a wage of 10 and kept hunger at 100% for over a year (report §4.5). Close a business that cannot pay for one hour at the lowest wage on offer for a set number of days in a row (the number is a parameter).

Design, settled:

- **Parameters**, all optional: `worker` (the type that sells labour); `wage` (that type's whole-number asking wage); `idle` (the producer's own counter property, uncapped, minimum 0); `idle_days` (default 0, meaning never). When `idle_days` > 0, the other three are required.
- **Condition.** At each run, after wear and before closing, a business is unable if it holds none of the good and its money is below w. w is the lowest `wage` among active workers still holding labour, that is, unsold offers, which expire only at the end of the tick. If no worker holds labour, the business is not unable.
- **Counter.** Unable: `idle` += 1. Otherwise `idle` = 0. When `idle` ≥ `idle_days`, the business closes through the same path as `close_below`.
- **Why this condition.** Market demand is cash ÷ price, so the business cannot buy one unit of the cheapest labour on offer. With no good it has no revenue either. That state is absorbing unless wages fall.
- **Why a window.** It lets floating wages fall first: at a 5.5% daily cut, a wage twice the firm's cash falls below it in about 13 days. Suggested model value: 30.
- **Information.** Reading posted wages matches the full visibility the posted-price markets already assume.
- **No statistical direction test.** Closing a zombie frees no labour or money that would produce anything, so no welfare effect is implied. Ticket 46 lets its capital move.

## Acceptance criteria

- [x] `idle_days` 3, money 8, no bread, unsold workers asking 10 and 12: `idle` goes 1, 2, 3 and the business closes on the third run. Its 8 goes to the owner, and its capital to the recipient.
- [x] Each of these resets `idle` to 0 and prevents the close: a sale on day 2 that lifts money to 20; holding one loaf; no worker holding labour.
- [x] With `idle_days` 0, existing fixtures are unchanged. Missing parameters are refused, naming them.
- [x] Money and capital are conserved and runs are deterministic. Checkpoint in the middle of a window, then resume, matches an uninterrupted run.
- [x] The description is updated.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request. Level may rise to Critical at triage, since closing moves money and capital.
2. Triaged and approved by the economist on the user's delegation (2026-12-19). The exit rule is liquidity-based (SRS 6.5, "liquidity insolvency"), uses only the firm's own state plus posted wages, and imposes no pattern.
3. `idle_days` defaults to null, not 0 (Master, during delivery): a 0 default is written into saved manifests and would change `checkpoint_compat`. Null and 0 both mean never. The `idle` event kind is declared only when `idle_days` > 0, so existing models' kinds are unchanged.

## Progress

- [x] An unable business counts `idle` up and closes at `idle_days`, passing money to the owner and capital to the recipient (`business_idle`).
- [x] A sale above the lowest wage, holding a loaf, or no worker holding labour resets `idle` (tests passed on arrival; the sale test fails if the reset is removed).
- [x] With `idle_days` > 0, install refuses a missing `worker`, `wage` or `idle` (naming each), an unknown worker type, and unusable `wage` or `idle` properties.
- [x] Money and capital conserved, runs deterministic, checkpoint mid-window resumes identically (tests passed on arrival).
- [x] Review (reviewer, economist) and VERIFY done; `idle_days` 0 kept unchanged by `checkpoint_compat`, `event_kinds` and the description fixtures.
