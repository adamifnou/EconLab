# Delivery order

Revised 2026-12-29 (fifth): 90 resolved (1.96×, kernel unchanged) and removed; 84 re-triaged by the economist and split with the user: 84 keeps the helicopter variant, p6 and p7h, and 98 (checkpoint command line and p7c) follows it. Earlier (fourth, 2026-12-28): 47, 88 and 89 resolved and removed; 93 (Lengnick exploratory runs) added after 81; the Wright (2005) docking, tickets 94–97, added as stream W after triage by the economist, on the user's request. Earlier (third): 92 resolved; S5 did not settle either (four of six tests fail in the engine and the reference), so under the pre-registered outcome the rules are final and 88 follows, with no swap ticket. Earlier (second): 91 resolved, its pilot rerun did not settle, and the user fixed one last test, S5, with its outcome written in advance (ticket 92). Earlier the same day: 87 resolved, the engine collapsed like the reference, and the user amended the protocol (ticket 91 first). Earlier revision 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised and triaged), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 84 Helicopter variant, p6, p7h | | ready-for-agent. Critical. |
| 2 | 98 Checkpoint command line, p7c | | After 84. Critical. |
| 3 | 81 Lengnick runs, comparison and report | | After 84 and 98. Pre-register the test against 80 (user approves) before any comparison. main, ic2, sens-* and all of p8 may run already; p6 and p7h after 84, p7c after 98. |
| 4 | 93 Lengnick exploratory runs | | After 81. Exploratory, not pre-registered; reported apart from the main result. Needs triage. |
| 5 | 42 Pattern report | | Not on the docking path. |
| 6 | 94 Wright protocol | W | Light, a document. Can also go in any gap. |
| 7 | 95 Wright mechanisms | W | After 94. Critical. |
| 8 | 96 Wright runs | W | After 95. |
| 9 | 97 Wright results | W | After 96. One heavy run, alone. |
| 10 | 52 Runner outflows and inputs | C | |
| 11 | 51 Runner overrides | C | After 42, as its own note says. |
| 12 | 50 Newcomer defaults | | Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 13 | 46 Capital on closure | D | 47 resolved. |

Stream C (runner) and stream W (Wright 2005 docking, `.scratch/wright-2005/`) are independent of the Lengnick path. Stream D is lowest priority. Other docking candidates are ranked in `docs/docking/candidates.md`.

Deliver in any gap: 72 (experiment events check), 75 (guide sections, Light) and 76 (double auction newcomers).

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR, which the user decided (2026-12-23) to draft after the docking. |
