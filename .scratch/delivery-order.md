# Delivery order

Revised 2026-12-24 after the audit by the reviewer (resolved tickets against the code) and the economist (open tickets against the SRS and the Lengnick protocol), approved by the user. It replaces the order of 2026-12-20. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 73 Wage event kinds | C | Fixes merged code: an experiment cannot name the wage modules' events. Small. |
| 2 | 74 Wage raises survive the period cut | B | Fixes merged code (61 with 56's S4 option). The modules compose in any order; `at = start` becomes required. |
| 3 | 40 Search | B | Unblocks the most (63, 64, 65, 71, 77). Settles the first-tick order, the storage of known sellers and the starting network. |
| 4 | 39 Expected-demand pricing | B | Opens vacancies; 62 waits on it. |
| 5 | 68 Mean price, full information | B | Small, no blocker. 41 and 70 read it. |
| 6 | 41 Household spending | B | The top modelling fix; 63 reads its plan. |
| 7 | 70 Village reads the plan | B | Straight after 41, so the existing models use the new spending rule. |
| 8 | 66 Expectations per period | B | Small. Supplies d_old to 39 (ruled 2026-12-24). |
| 9 | 63 Sequential purchases | B | After 40. |
| 10 | 62 Options on 39 | B | After 39. |
| 11 | 79 Coverage report and test progress | | Requested by the user (2026-12-24): numbers in status reports. Light. |
| 12 | 65 Job search variants | B | After 40. |
| 13 | 71 Mean over known sellers | B | After 40 and 68. |
| 14 | 77 Series read inside a period | B | After 39 and 40; 67 needs it. |
| 15 | 67 Lengnick series | B | After 62, 63 and 77. |
| 15a | 82 planned_shopping beside employment | | Blocks 43. Triaged 2026-12-27. |
| 15b | 83 Order within a month | | After 82; blocks 43. Triaged 2026-12-27. |
| 16 | 43 Lengnick engine inputs and fingerprint | | Needs everything above. No longer waits on 42. Split (user, 2026-12-27): 43, then 80, then 81. |
| 16a | 80 Lengnick clean-room reference | | Independent of 43; needs triage. |
| 16b | 81 Lengnick runs, comparison and report | | After 43 and 80; needs triage. |
| 17 | 42 Pattern report | | Not on the docking path. |
| 18 | 52 Runner outflows and inputs | C | |
| 19 | 51 Runner overrides | C | After 42, as its own note says. |
| 20 | 50 Newcomer defaults | | After 70. Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 21 | 47 Zombie businesses | D | Not on the docking path: Lengnick has no firm exit. |
| 22 | 46 Capital on closure | D | After 47. |

Streams B (Lengnick building blocks) and C (runner) are independent. Stream D is lowest priority.

Deliver in any gap: 72 (experiment events check), 75 (guide sections, Light) and 76 (double auction newcomers).

New tickets 73–77 were triaged and approved by the economist on 2026-12-24.

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 78 Monthly seller search | Needs triage by the economist. Raised in the review of 64. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR, which the user decided (2026-12-23) to draft after the docking. |
