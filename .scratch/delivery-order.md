# Delivery order

Decided 2026-12-20 by the economist on the user's delegation, after an audit of every ticket by the reviewer. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 34 Gode–Sunder protocol | A | Writing only. Both papers are on hand. |
| 2 | 54 Start or end of a period | B | Touches every module's `offset`. Land it first to avoid conflicts with 59, 47 and 46. |
| 3 | 55 Whole-number maths | B | Shared by 41, 61, 62, 64 and 65. |
| 3b | 68 Mean price, full information | B | No blocker. 41 and 70 read it. |
| 4 | 56 Employment | B | 39, 40, 57, 58 and 61–65 build on it. |
| 5 | 35 Double auction | A | |
| 6 | 52 Runner outflows and inputs | C | |
| 7 | 53 Event kinds | C | Stops a misspelt event name from silently recording 0. |
| 8 | 36 Gode–Sunder replication | A | The first published docking result. |
| 9 | 59 Proportional money creation | B | After 54: both change `issued_money.rs`. |
| 10 | 57 Firm payout | B | |
| 11 | 58 Reservation wages | B | Before 40, which uses its rule. |
| 12 | 66 Expectations per period | B | |
| 13 | 39 Expected-demand pricing | B | |
| 14 | 40 Search | B | |
| 15 | 61 Vacancy-driven wages | B | |
| 16 | 62 Options on 39 | B | |
| 17 | 63 Sequential purchases | B | |
| 18 | 64 Seller search variants | B | |
| 19 | 65 Job search variants | B | |
| 20 | 71 Mean over known sellers | B | After 40. |
| 21 | 67 Lengnick series | B | |
| 22 | 51 Runner overrides | C | Touches runner code that 52 and 53 also change. |
| 23 | 60 Branch from a checkpoint | C | |
| 24 | 41 Household spending | B | Decided by the user (2026-12-20). Ready once 54 and 55 are resolved, so it may move up to any point after 55. |
| 24b | 70 Village reads the plan | B | Straight after 41, so the existing models use the new spending rule. |
| 25 | 42 Pattern report | | Blocked by 41. |
| 26 | 43 Lengnick replication | | Needs everything above. |
| 27 | 47 Zombie businesses | D | Not on the docking path: Lengnick has no firm exit. |
| 28 | 46 Capital on closure | D | After 47. |
| 29 | 45 Fiscal module | D | Lengnick has no state. |

Streams A (Gode–Sunder), B (Lengnick building blocks) and C (runner) are independent. Stream D is lowest priority.

## Not in the order

| Ticket | Why |
|---|---|
| 50 Newcomer defaults | Paused by the user until 39 and 41 land. Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR. After the docking. |
| 43 | Also needs-info: the clean-room reference. The economist recommends `qa` writes it, as in 36. |

69 (two shortcuts, `.scratch/maintenance/`) has no blockers and no deadline. Deliver it in any gap. Part A may go alone.
