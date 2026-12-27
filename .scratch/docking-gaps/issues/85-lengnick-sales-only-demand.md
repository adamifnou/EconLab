# 85: Sales-only demand for Lengnick sensitivity run S1

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 43
**SRS:** 17.3

## Goal

Found at ticket 43's step 6 (2026-12-27). Protocol §4 A2 and §7.9 S1: d_old counts units *sold* instead of units requested. `planned_shopping` writes only `requested` and `shortfall`; no per-firm sales property exists for `adaptive_expectations` to observe, so `experiments/sens-S1.json` is not written.

## Acceptance criteria

- [ ] A firm property holding the goods it sold in the period (summed over the month), written by an existing module's option.
- [ ] `sens-S1` overrides `adaptive_expectations` to observe it. Generated; covered by ticket 43's experiment-file test.

## Progress

- B1: `planned_shopping` takes an optional `sold`: each tick every active producer's property is overwritten with the units it sold, 0 if not visited (validated like `requested`).
- B2: ic1 and ic2 firms declare `sold`; generated `experiments/sens-S1.json` overrides `planned_shopping.sold` and `adaptive_expectations.observed` to `sold`. Per tick Σ sold = goods leaving firms, sold ≤ requested. Main's fingerprint unchanged (`check:lengnick`).
- Review (reviewer, round 1): `sold` naming `requested`'s property is refused; reset of `sold` on a later tick and the price refusal pinned; README notes S1's `requested_sum` holds sales.

## Comments

**Economist triage (2026-12-27, on the user's request):** Status ready-for-agent, Standard, blocked by 43. Route: optional `sold` on `planned_shopping`, mirroring `requested` (units sold to the firm this tick, overwritten each tick, 0 if not visited); declare `sold` on the firm type in ic1 and ic2 (unused in main; the fingerprint hashes rows, so unchanged). sens-S1 overrides `planned_shopping.sold = "sold"` and `adaptive_expectations.observed = "sold"`. Criteria: Σ_f sold equals the tick's `sales_goods` flow; sold ≤ requested at every firm; unset, runs are bit-identical. Example: a household wants 3,000 milli-goods, firm A holds 1,000: A requested 3,000, sold 1,000; B requested 2,000, sold 2,000; Σ sold 3,000. In S1 firm size becomes sales (harmless: sensitivity reports P1–P3 only). Test: `cargo test -p econlab-mechanisms --test planned_shopping`, then `--test lengnick`.
