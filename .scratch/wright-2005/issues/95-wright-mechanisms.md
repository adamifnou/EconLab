# 95: Mechanisms for the Wright 2005 docking

**Status:** ready-for-agent
**Level:** Critical (money, randomness, firm birth and death)
**Blocked by:** 94
**SRS:** 3.2, 6.2, 17.3
**Test seams:** new `crates/mechanisms/tests/wright.rs` through `Model::step_days`, `descriptions.rs`, the checkpoint tests
**Test command:** `CARGO_BUILD_JOBS=4 cargo test -p econlab-mechanisms --test wright`, then `npm run check`

## Goal

Build what ticket 94's mapping lists as missing. The economist expects one module that runs Wright's activation loop (N activations a month, with replacement, in keyed random order) and a holder for the market pool V. Each mechanism is general and opt-in, with defaults that leave existing fixtures unchanged. If the mapping finds more than one independent behaviour, split this ticket.

## Acceptance criteria

- [ ] Each rule in 94's "missing" list has a module or option, tested against a hand-worked example from the paper's rules.
- [ ] Coins are conserved exactly in every month; no amount is created or destroyed.
- [ ] Runs are deterministic, and checkpoint and resume match.
- [ ] The kernel depends on no mechanism (SRS 3.2).
- [ ] Descriptions are updated, including randomness streams.

## Comments

**Economist triage (2026-12-28):** Ready-for-agent, Critical, blocked by 94. Do not split, now or later. The five rules interleave inside each activation and share V and the employer links, so separate modules would break SR1's order. No existing module covers a rule. `employment` needs separate worker and firm types and pays daily labour for goods; `business` founds firms from capital, where Wright's are born by hiring; `posted_prices` needs goods and prices; `payout` pools profits, where M1 pays the owner directly. Only `fixed_money` is reused, with V as a pool entity holding money. Build one opt-in module: one tick = N activations drawn with replacement (draws, not a shuffle), one stream per tick with fixed splits per rule. It should write yearly accumulators (income, revenue, wages paid) and a `demise` event for 96. Hand test: A, B, C hold 100 each, V=0. Act 1: a=A, c=B, 100>50, so A is hired. b=C spends 40 (C 60, V 40). M1 draws 25 (B 125, V 15). Act 2: a=B, b=A spends 100 (A 0, V 115). M1 draws 115 (B 240, V 0). u=max(1−4,0)=0. W1 pays 90 (B 150, A 90). Total 300 at every step. Firing: m_a=40 with 2 workers gives u=2, a demise. Also test 300 payrolls short of funds, to show no bias to low ids.
