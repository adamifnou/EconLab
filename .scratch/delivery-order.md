# Delivery order

Revised 2027-01-02 (twenty-second): 110 triaged by the economist and dev, approved by the user; 126 (several creditors), 127 (default rules) and 128 (bank insolvency) added after 124, needing triage. Earlier (twenty-first): 123 resolved and removed. Earlier (twentieth, 2027-01-01): 109 resolved and removed. Earlier (nineteenth): 109 triaged by the economist, the user answered its questions; 123 (collateral) inserted before 110, 124 (credit in the flagship village) after 110, 125 (`fixed_money` level check) not in the order. Earlier (eighteenth, 2026-12-31): 76, 75 and 107 resolved and removed. Earlier (seventeenth): 115, 114, 50 and 46 resolved and removed; 122 (buyer funding, raised by 46) noted under Phase 3. Earlier (sixteenth, 2026-12-30): 113 resolved by the economist's triage and removed; 115 and 114 added ahead of 50, which waits for both. Earlier (fifteenth): 50 paused by the user behind 113 (seed 18 still collapses); 113 added ahead of it. Earlier (fourteenth): 51 resolved and removed. Earlier (thirteenth): 52 resolved and removed. Earlier (twelfth): 105, 106 and 72 resolved and removed. Earlier (eleventh, 2026-12-29): 42 resolved and removed. **The user decided to build first and leave docking for later.** The economist and the developer proposed this order and tickets 105–112, and the user approved it, with the accounting ADR (108) moved ahead of docking. Earlier (tenth): 103 resolved and removed. Earlier (ninth): 42 split on the user's decision; 103 (runner data) goes first, and 104 (village exit-hazard run) is scheduled after the build. Earlier (eighth): 100 resolved (comparison tooling; amendment "2026-12-29, third" fixes the 20-run sensitivity verdict) and removed. Earlier (seventh): 99 resolved (pre-registration amendment approved by the user) and removed; 102 (butterfly run) added. Earlier (sixth): 84 and 98 resolved and removed; 81 split on the economist's triage, approved by the user, into 99 (amendment), 100 (tooling) and 101 (full runs), 81 keeping the report; the user scheduled the full runs (101, then 81) for after the EconLab build, and allows only experiments under two hours until then. Earlier (fifth): 90 resolved (1.96×, kernel unchanged) and removed; 84 re-triaged by the economist and split with the user: 84 keeps the helicopter variant, p6 and p7h, and 98 (checkpoint command line and p7c) follows it. Earlier (fourth, 2026-12-28): 47, 88 and 89 resolved and removed; 93 (Lengnick exploratory runs) added after 81; the Wright (2005) docking, tickets 94–97, added as stream W after triage by the economist, on the user's request. Earlier (third): 92 resolved; S5 did not settle either (four of six tests fail in the engine and the reference), so under the pre-registered outcome the rules are final and 88 follows, with no swap ticket. Earlier (second): 91 resolved, its pilot rerun did not settle, and the user fixed one last test, S5, with its outcome written in advance (ticket 92). Earlier the same day: 87 resolved, the engine collapsed like the reference, and the user amended the protocol (ticket 91 first). Earlier revision 2026-12-27 after the economist's audit of the Lengnick docking (tickets 85 and 86 resolved; 87–90 raised and triaged), approved by the user. It replaces the order of 2026-12-24. One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## The order

| # | Ticket | Level | Why here |
|---|---|---|---|
| 1 | 110 Insolvency | Critical | 123 resolved. Triaged and approved 2027-01-02. |
| 2 | 124 Credit in the flagship village | Critical | After 110. Triaged and approved 2027-01-01. Build, then a pre-registered run under 2 h. |
| 3 | 111 Households choose hours, 112 Rules read market signals | Critical | Need triage. Fit between 1–2, one at a time. |
| 4 | 126 Several creditors, 127 Default rules, 128 Bank insolvency | Critical | After 110. Need triage. |

One ticket per session, delivered with `/deliver`. When a ticket is resolved, take the next one whose blockers are all resolved. Resolved tickets are no longer listed.

## Docking, later

In this order, after the build: Wright 94 → 95 → 96 → 97 (94 is a document and may fill a gap); 102 (needs triage before 101); 104 (run V, 2 h or more); then **freeze and tag the build commit and record its hash**; then 101 (with 93 as its exploratory appendix) → 81. Other candidates: `docs/docking/candidates.md`. Optional, under 2 hours, exploratory: a 20-against-20 engine/reference Lengnick run to warn of drift.

## Not in the order

| Ticket | Why |
|---|---|
| 122 Buyers fund capital purchases | Needs triage. Raised by 46 (no buyer has spare cash); likely after 109, since credit is one candidate. |
| 125 `fixed_money` checks the level | Triaged and approved 2027-01-01. Standard; can go any time. |
| 31 Relative need variation | Deferred to Phase 5 by the economist. |
