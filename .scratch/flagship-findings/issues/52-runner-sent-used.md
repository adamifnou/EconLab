# 52: The runner measures outflows and inputs

**Status:** ready-for-agent
**Level:** Critical (as ticket 48: it reads every transaction, and reconciling stocks with flows rests on it)
**Blocked by:** none
**SRS:** 4.6, 16.4
**Test seams:** `Experiment::from_text` and `run_in_order` in `crates/experiment/tests/`; the command-line tool for the flagship check (economist, 2026-12-20)
**Test command:** `cargo test`

## Goal

Raised in the review of ticket 48 (2026-12-19). `transferred` counts a transfer by the receiver's type, and `made` counts transformation outputs only. So nothing shows a type's outflow by transfer, or the inputs it uses up, and a type's stock cannot be reconciled with its flows (SRS 4.6). Two examples:
- A bakery holds 10 bread, makes 5 and sells 4. The 4 shows only as household inflow.
- Flour falls from 20 to 12 when 8 becomes bread, and no flow shows the 8.

The draft's item 3, event-name checks, is split into ticket 53.

Design, settled:

- **`sent`:** {`change`: "sent", `resource`, `entity_type`?, `event`?}. The amounts of `Transferred` changes of the resource, counted by the sender's (`from`) type. Without `entity_type` it equals `transferred` without one, which is gross volume.
- **`used`:** {`change`: "used", `resource`, `entity_type`?, `event`?}. The amount of the resource among the inputs of `Transformed` changes, counted by the transforming entity's type. It mirrors `made`.
- Both are checked like the other resource changes: they need a resource, and take no property and no `where`. They are summed over the window from each tick's own events, like the other flows.
- **The identity.** For living entities of type T and resource R over a window: closing stock = opening stock + added + transferred + made − removed − expired − sent − used, each flow filtered by T and R.
  - A transfer between two entities of type T appears in both `transferred` and `sent`, and nets out.
  - The identity is exact because an entity cannot end while it holds stock (`crates/kernel/src/world.rs:300`).

## Acceptance criteria

- [ ] Hand table on `tests/trade-village.json`, `every` 3, 6 days. The fixture has 2 households (need 3, hours 8) and 1 bakery that turns 8 labour into 4 bread. Each day 16 labour goes to the bakery, which uses it to make 8 bread. 6 bread go to the households, who eat them, and 2 stay with the bakery.

| flow | row 3 | row 6 |
|---|---|---|
| sent, bread, entity_type bakery | 18 | 18 |
| sent, bread, entity_type household | 0 | 0 |
| sent, labour, entity_type household | 48 | 48 |
| sent, labour, entity_type bakery | 0 | 0 |
| sent, labour, no entity_type | 48 | 48 |
| sent, labour, event assign | 48 | 48 |
| sent, labour, event allocate | 0 | 0 |
| used, labour, entity_type bakery | 48 | 48 |
| used, labour, entity_type household | 0 | 0 |
| used, labour, event produce | 48 | 48 |
| used, labour, event allocate | 0 | 0 |
| used, bread (only ever an output) | 0 | 0 |

- [ ] Reconciliation on the same fixture, both windows. The closing stock comes from a `stock` metric; the opening stock is 0 at tick 0, and the previous row after that.

| type, resource, window | open | +added | +transferred | +made | −removed | −expired | −sent | −used | close |
|---|---|---|---|---|---|---|---|---|---|
| bakery, bread, ticks 1–3 | 0 | 0 | 0 | 24 | 0 | 0 | 18 | 0 | 6 |
| bakery, bread, ticks 4–6 | 6 | 0 | 0 | 24 | 0 | 0 | 18 | 0 | 12 |
| household, bread, each window | 0 | 0 | 18 | 0 | 18 | 0 | 0 | 0 | 0 |
| household, labour, each window | 0 | 48 | 0 | 0 | 0 | 0 | 48 | 0 | 0 |
| bakery, labour, each window | 0 | 0 | 48 | 0 | 0 | 0 | 0 | 48 | 0 |

- [ ] Flagship model (`docs/research/2026-12-19-flagship/model.json`), seed 1, 360 days, `every` 30, through the command-line tool. For (bakery, bread), (bakery, capital), (household, bread) and (state, capital), each of the 11 windows from ticks 30–60 to 330–360 satisfies the identity exactly, between consecutive `stock` rows. This covers foundings, closures, deaths and inheritance.
- [ ] `sent` and `used` with a property, without a resource, or with a `where` are refused before any run, like the other resource changes.
- [ ] Existing experiment files give identical output. Output is deterministic and does not depend on run order.
- [ ] The doc comments on `FlowChange` state each new kind's counting rule and the identity.

## Decisions

1. Drafted by the Master from the ticket 48 reviews (2026-12-19).
2. Triaged and approved by the economist on the user's delegation (2026-12-20). Reason: outflows and inputs by type close the SRS 4.6 identity for each holder type, which the sector checks of the SFC work (roadmap item 4) need. Event-name checks need a new model-crate interface, so they move to ticket 53.
3. Out of scope: a `decrease` flow for properties. In today's catalogue money is a property, and a property total cannot be reconciled from writes alone. Values set at creation are not changes, and nothing stops an entity from ending with a non-zero property. Money reconciliation therefore belongs with balance sheets (ticket 44).
4. Priority: next after 50, before 37 and 42.
5. Audit (economist and reviewer, 2026-12-24; approved by the user). The note "before 37 and 42" is stale; see `.scratch/delivery-order.md`.

## Progress
- `sent`: sums transfers by the sender's type and event (hand table rows).
- `used`: sums transform inputs by the transformer's type and event; the identity is in `FlowChange`'s doc comment.
- Refusals: `sent` and `used` with a property, without a resource or with a `where` (passed at once; shared validation).
- Reconciliation on trade-village: every column and the identity, both windows (passed at once).
- Flagship reconciliation through the CLI: the four pairs plus (bakery, labour), 11 windows, nonzero sent and used seen (passed at once).
- Output order independence covers `sent` and `used` with nonzero values (passed at once).
- Review fixes: lifecycle guard on the flagship test; made and used share one arm; the identity's assumptions documented.
