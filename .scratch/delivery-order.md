# Delivery order

Revised 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Stream | Why here |
|---|---|---|---|
| 1 | 87 Lengnick pilot | | The gate: the reference (80) collapsed at paper size and the engine shares its rules. Under a minute of compute; decides whether 81's runs are worth doing. Needs triage. |
| 2 | 88 Missing metrics | | Cuts, money by type, zero-employee firms; without them 81 runs twice. After 87. Needs triage. |
| 3 | 89 P8c k sweep | | Bug: k = 3–6 run as k = 7. Critical. Needs triage. |
| 4 | 84 Helicopter runs (p6, p7c) | | needs-info. Moves p7h onto the helicopter start. |
| 5 | 90 Profiling | | After 87; 3–5× expected before about 147 core-hours of runs. Needs triage. |
| 6 | 81 Lengnick runs, comparison and report | | After 84, 87–90. Pre-register the test against 80 (user approves) before any comparison. main, ic2, sens-* and the p8 κ and θ sweeps may run once 87 and 88 are done. |
| 7 | 42 Pattern report | | Not on the docking path. |
| 8 | 52 Runner outflows and inputs | C | |
| 9 | 51 Runner overrides | C | After 42, as its own note says. |
| 10 | 50 Newcomer defaults | | Branch `feature/50-varied-village-newcomer-defaults` holds its RED test (3f2187d). Start from it, don't delete it. |
| 11 | 47 Zombie businesses | D | Not on the docking path: Lengnick has no firm exit. |
| 12 | 46 Capital on closure | D | After 47. |

Stream C (runner) is independent. Stream D is lowest priority.

Deliver in any gap: 72 (experiment events check), 75 (guide sections, Light) and 76 (double auction newcomers).

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
| 44 Balance sheets | Needs the user's approval of the Phase 3 accounting ADR, which the user decided (2026-12-23) to draft after the docking. |
