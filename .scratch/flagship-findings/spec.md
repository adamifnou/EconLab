# Gaps found by the flagship simulation

Source: `docs/research/2026-12-19-flagship-simulation.md` (economist, 2026-12-19). The richest model the catalogue could express fell, on every seed, into a deflationary demand trap, and stayed there. The report traces it to four leaks: satiated demand, profit payout to satiated owners, no transfers, and stranded capital with a state that never spends. It also found tool and documentation gaps.

Tickets here cover what no existing ticket does. Findings that existing tickets already cover were added to those tickets as comments:

- Satiated demand, the root leak: ticket 41 (household spending).
- Cost-blind pricing: ticket 39 (expected-demand pricing with a markup band).
- No credit, no endogenous cycle: ticket 44 (balance sheets).

| Ticket | Finding (report section) |
|---|---|
| 45 | The state is a pure sink; no transfers or pensions (§5, §8.3) |
| 46 | A closed business's capital is lost to the state forever (§4.3, §8.4) |
| 47 | Zombie businesses: too little cash to hire, too much to close (§4.5, §7.5) |
| 48 | The experiment runner cannot see stocks or flows, records every tick, and cannot override rules (§7.2–7.3) |
| 49 | `adaptive_expectations` refuses a bounded carry property, and the guide does not cover the module (§7.1) |
| 50 | `varied-village` gives newcomers a wage or price of 1 (§2.5, §7.5) |
