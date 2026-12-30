# Delivery order

Revised 2026-12-30 (sixteenth): 113 resolved by the economist's triage and removed; 115 and 114 added ahead of 50, which waits for both. Earlier (fifteenth): 50 paused by the user behind 113 (seed 18 still collapses); 113 added ahead of it. Earlier (fourteenth): 51 resolved and removed. Earlier (thirteenth): 52 resolved and removed. Earlier (twelfth): 105, 106 and 72 resolved and removed. Earlier (eleventh, 2026-12-29): 42 resolved and removed. **The user decided to build first and leave docking for later.** The economist and the developer proposed this order and tickets 105–112, and the user approved it, with the accounting ADR (108) moved ahead of docking. Earlier (tenth): 103 resolved and removed. Earlier (ninth): 42 split on the user's decision; 103 (runner data) goes first, and 104 (village exit-hazard run) is scheduled after the build. Earlier (eighth): 100 resolved (comparison tooling; amendment "2026-12-29, third" fixes the 20-run sensitivity verdict) and removed. Earlier (seventh): 99 resolved (pre-registration amendment approved by the user) and removed; 102 (butterfly run) added. Earlier (sixth): 84 and 98 resolved and removed; 81 split on the economist's triage, approved by the user, into 99 (amendment), 100 (tooling) and 101 (full runs), 81 keeping the report; the user scheduled the full runs (101, then 81) for after the EconLab build, and allows only experiments under two hours until then. Earlier (fifth): 90 resolved (1.96×, kernel unchanged) and removed; 84 re-triaged by the economist and split with the user: 84 keeps the helicopter variant, p6 and p7h, and 98 (checkpoint command line and p7c) follows it. Earlier (fourth, 2026-12-28): 47, 88 and 89 resolved and removed; 93 (Lengnick exploratory runs) added after 81; the Wright (2005) docking, tickets 94–97, added as stream W after triage by the economist, on the user's request. Earlier (third): 92 resolved; S5 did not settle either (four of six tests fail in the engine and the reference), so under the pre-registered outcome the rules are final and 88 follows, with no swap ticket. Earlier (second): 91 resolved, its pilot rerun did not settle, and the user fixed one last test, S5, with its outcome written in advance (ticket 92). Earlier the same day: 87 resolved, the engine collapsed like the reference, and the user amended the protocol (ticket 91 first). Earlier revision 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised and triaged), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Level | Why here |
|---|---|---|---|
| 1 | 115 Step rounding | Critical | Mechanism fix; may move the docking fingerprint. Blocks 50. |
| 2 | 114 Varied-village spends from the plan | Critical | After 115, so its 20-seed count measures both fixes. 20-seed count is heavy: run it alone. Blocks 50. |
| 3 | 50 Newcomer defaults | Standard | After 114 and 115. Branch `feature/50-varied-village-newcomer-defaults` is rebased and holds RED 5b12125 and GREEN 13bc220; resume it. |
| 4 | 76 Double auction newcomers | Critical | Gode–Sunder fixtures must stay unchanged (`check:docking`). |
| 5 | 75 Guide sections | Light | After 76, so `double_auction`'s section is written once. |
| 6 | 46 Capital on closure | Critical | Its direction test (24 seeds × 360 days) is heavy: run it alone. |
| 7 | 107 Scale baseline | Light | Needs triage. Before 44 adds a check every tick. Heavy: alone, under 2 h. |
| 8 | 108 Accounting ADR | Light | Needs the user's approval. Opens Phase 3. |
| 9 | 44 Balance sheets | Critical | After 108. |
| 10 | 109 Loans and interest | Critical | After 44. |
| 11 | 110 Insolvency | Critical | After 109 and 46. |
| 12 | 111 Households choose hours, 112 Rules read market signals | Critical | Need triage. Fit between 10–12, one at a time. |

One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## Docking, later

In this order, after the build: Wright 94 → 95 → 96 → 97 (94 is a document and may fill a gap); 102 (needs triage before 101); 104 (run V, 2 h or more); then **freeze and tag the build commit and record its hash**; then 101 (with 93 as its exploratory appendix) → 81. Other candidates: `docs/docking/candidates.md`. Optional, under 2 hours, exploratory: a 20-against-20 engine/reference Lengnick run to warn of drift.

## Not in the order

| Ticket | Why |
|---|---|
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
