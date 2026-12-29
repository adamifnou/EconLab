# Delivery order

Revised 2026-12-29 (ninth): 42 split on the user's decision; 103 (runner data) goes first, and 104 (village exit-hazard run) is scheduled after the build. Earlier (eighth): 100 resolved (comparison tooling; amendment "2026-12-29, third" fixes the 20-run sensitivity verdict) and removed. Earlier (seventh): 99 resolved (pre-registration amendment approved by the user) and removed; 102 (butterfly run) added. Earlier (sixth): 84 and 98 resolved and removed; 81 split on the economist's triage, approved by the user, into 99 (amendment), 100 (tooling) and 101 (full runs), 81 keeping the report; the user scheduled the full runs (101, then 81) for after the EconLab build, and allows only experiments under two hours until then. Earlier (fifth): 90 resolved (1.96×, kernel unchanged) and removed; 84 re-triaged by the economist and split with the user: 84 keeps the helicopter variant, p6 and p7h, and 98 (checkpoint command line and p7c) follows it. Earlier (fourth, 2026-12-28): 47, 88 and 89 resolved and removed; 93 (Lengnick exploratory runs) added after 81; the Wright (2005) docking, tickets 94–97, added as stream W after triage by the economist, on the user's request. Earlier (third): 92 resolved; S5 did not settle either (four of six tests fail in the engine and the reference), so under the pre-registered outcome the rules are final and 88 follows, with no swap ticket. Earlier (second): 91 resolved, its pilot rerun did not settle, and the user fixed one last test, S5, with its outcome written in advance (ticket 92). Earlier the same day: 87 resolved, the engine collapsed like the reference, and the user amended the protocol (ticket 91 first). Earlier revision 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised and triaged), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 102 Lengnick butterfly run | | Needs triage. Its mechanism now; any run of two hours or more goes with 101. Raised by the user (2026-12-29). |
| 2 | 93 Lengnick exploratory runs | | After 81 (101's row); triage may go here. Exploratory, not pre-registered; reported apart from the main result. Needs triage. |
| 3 | 103 Runner data for the pattern report | C | Split from 42 by the user (2026-12-29). |
| 4 | 42 Pattern report | | After 103. Run L only (about 77 min); pre-registered in `docs/patterns/pre-registration.md`. |
| 5 | 94 Wright protocol | W | Light, a document. Can also go in any gap. |
| 6 | 95 Wright mechanisms | W | After 94. Critical. |
| 7 | 96 Wright runs | W | After 95. |
| 8 | 97 Wright results | W | After 96. One heavy run, alone. |
| 9 | 52 Runner outflows and inputs | C | |
| 10 | 51 Runner overrides | C | After 42, as its own note says. |
| 11 | 50 Newcomer defaults | | Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 12 | 46 Capital on closure | D | 47 resolved. |
| 13 | 101 Lengnick full runs (about 3.5 days), then 81 report | | Scheduled by the user (2026-12-29) for when the EconLab build is finished. Then 93, 104 (village exit hazard, 100 seeds), and 96–97 if over two hours. |

Stream C (runner) and stream W (Wright 2005 docking, `.scratch/wright-2005/`) are independent of the Lengnick path. Stream D is lowest priority. Other docking candidates are ranked in `docs/docking/candidates.md`.

Deliver in any gap: 72 (experiment events check), 75 (guide sections, Light) and 76 (double auction newcomers).

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR, which the user decided (2026-12-23) to draft after the docking. |
