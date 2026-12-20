# Gaps found by the Lengnick docking protocol

Source: `docs/docking/lengnick-2013.md` §5, "Rules with no ticket" (ticket 37, approved by the economist 2026-12-20). Docking Lengnick (2013) needs behaviours that no module or ticket provides. Each ticket here builds a **general, opt-in** mechanism. Lengnick's values are one parameterisation of it, never hard-coded, so docking validates the general modules (ticket 37's goal). Defaults leave every existing fixture unchanged.

The Master found one gap the protocol does not list: EconLab's labour is a daily spot market (`posted_prices`), so there is no lasting job. Tickets 39 (hire and fire) and 40 (job search) assume one, and SRS 9.3 requires employment contracts. Ticket 56 provides it.

| Ticket | Protocol item | Rule |
|---|---|---|
| 54 | 13 | Processes run at the start or the end of a period |
| 55 | 11 | Whole-number maths helpers: x^α, random percentage steps, exact ratios |
| 56 | 2 + new | Employment: one employer per worker, daily labour, wages paid each period, emergency wage cut |
| 57 | 1 | Firm payout: a cash buffer, profit pooled and shared in proportion to money |
| 58 | 3 | Reservation wages: cut after an unemployed period, raised to income |
| 59 | 10 | Money creation in proportion to holdings (helicopter drop) |
| 60 | 12 | Branch continuations from a checkpoint under a new seed |
| 61 | 5 | Wages driven by vacancies |
| 62 | 4, 6 | Options on ticket 39: employment target, firing lag, price-adoption probability |
| 63 | 8 | Sequential daily purchases with a stop threshold |
| 64 | 7 + price-search fit | Seller search variants: price search and quantity search |
| 65 | 9 | On-the-job search, and first-acceptable job acceptance |
| 66 | §5 "Check" (d_old) | Expectations observe a period total |
| 67 | P1–P5 series | Runner series for the Lengnick statistics |
| 68 | eq 11 (P_h) | The mean price an agent sees: full information |
| 71 | eq 11 (P_h) | The same, over an agent's known sellers |

Out of scope: the consumption rule c = min((m/P)^α, m/P) stays with ticket 41, which waits for the user's decision. Docking series and statistics stay with ticket 43.

## Suggested order (Master)

54, 55, 56, 59 and 60 have no blockers. Then 57 and 58. Then 39 (after 54 and 56) and 40 (labour side after 56). Then 61, 62, 63 → 64, 65. Then 43.

66–68 were added after the economist's ordering review (2026-12-20). The full delivery order is in `.scratch/delivery-order.md`.
