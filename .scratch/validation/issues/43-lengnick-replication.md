# 43: Lengnick replication and report

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 32, 33, 37, 38, 39, 40, 41, 54–68, 71, 73, 74, 77, 78
**SRS:** 17.1, 17.3
**Test seams:** the experiment file through `crates/experiment`; the comparison against ticket 37's pre-registered statistics (Master's proposal: confirm at delivery)
**Test command:** `npm run check`

## Goal

Express Lengnick (2013) as a manifest built from tickets 38–41 and test the criteria pre-registered in ticket 37.

A clean-room reference implementation, written by `qa` from the paper as in ticket 36, supplies the distributional comparison.

## Acceptance criteria

- [ ] Relational equivalence to the published results, per ticket 37's criteria.
- [ ] Distributional equivalence against a clean-room reference that `qa` writes from the paper.
- [ ] Deviations are logged.
- [ ] Results are bit-identical across the supported environments.
- [ ] The economist reviewer passes the report.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. The user (2026-12-23): `qa` writes the clean-room reference from the paper, as in ticket 36; no request for Lengnick's Java source.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). The 42 blocker is dropped: 42 is a general pattern report and Lengnick has no firm exit. Bit-identical results are required per environment; across platforms only for runs a fingerprint covers (protocol §1, ADR 0002). Name those runs before the replication starts.

## Progress

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** The helicopter drop (p.113) must go through an authorised money-creation mechanism. Lengnick's Java source is available on request (fn 10, p.104) and would settle the open cost question better than a clean-room rewrite. The protocol's mapping table will list rules with no ticket yet: profit pro rata to money, the χ buffer, the emergency wage cut, reservation wages.

**Economist, review of 63 (2026-12-24):** sequential shopping (63) is reachable only through `adjusting_prices`, which also runs a daily labour market, owns `price` and `wage`, and reprices sellers after each market. Settle how Lengnick's monthly price and wage rules compose with it (property ownership); price percent 0 freezes the daily repricing.
