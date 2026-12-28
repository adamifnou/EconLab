# Delivery order

Revised 2026-12-28 (third): 92 resolved; S5 did not settle either (four of six tests fail in the engine and the reference), so under the pre-registered outcome the rules are final and 88 follows, with no swap ticket. Earlier (second): 91 resolved, its pilot rerun did not settle, and the user fixed one last test, S5, with its outcome written in advance (ticket 92). Earlier the same day: 87 resolved, the engine collapsed like the reference, and the user amended the protocol (ticket 91 first). Earlier revision 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised and triaged), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 88 Missing metrics | | Cut sizes (`employment` `cut_size`), money by type, idle firms; without them 81 runs twice. |
| 2 | 89 P8c k sweep | | Bug: k = 3–6 run as k = 7. `known` drops surplus links. Critical. |
| 3 | 90 Profiling | | After 88 (the bit-identity guard covers the new columns) and 89 (profiling includes low k). Target ≥ 3×. |
| 4 | 84 Helicopter runs (p6, p7c) | | needs-info. Holds back only p6, p7c and p7h, so it can follow 90. |
| 5 | 81 Lengnick runs, comparison and report | | After 84, 88–91. Pre-register the test against 80 (user approves) before any comparison. main, ic2, sens-* and all of p8 may run once 88–91 are done. |
| 6 | 42 Pattern report | | Not on the docking path. |
| 7 | 52 Runner outflows and inputs | C | |
| 8 | 51 Runner overrides | C | After 42, as its own note says. |
| 9 | 50 Newcomer defaults | | Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 10 | 47 Zombie businesses | D | Not on the docking path: Lengnick has no firm exit. |
| 11 | 46 Capital on closure | D | After 47. |

Stream C (runner) is independent. Stream D is lowest priority.

Deliver in any gap: 72 (experiment events check), 75 (guide sections, Light) and 76 (double auction newcomers).

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR, which the user decided (2026-12-23) to draft after the docking. |
