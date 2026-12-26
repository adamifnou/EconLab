# 43: Lengnick engine inputs and fingerprint

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 32, 33, 37, 38, 39, 40, 41, 54–68, 71, 73, 74, 77, 78
**SRS:** 17.1, 17.3
**Test seams:** the manifests and experiment files in `docs/docking/lengnick-2013/` through `crates/experiment` (integration tests in `crates/experiment/tests/lengnick.rs`); the fingerprint script `tools/docking/lengnick/fingerprint.ts`, run by `npm run check`
**Test command:** `npm run check`

## Goal

Express Lengnick (2013) as manifests and experiment files built from the modules of tickets 38–41 and 54–78, following the protocol `docs/docking/lengnick-2013.md` (§2, §5 mapping, §6 run design, §8 fixed-point plan). Commit a fingerprint of `main/0` at full length, and time it so the user can schedule ticket 81's runs.

The clean-room reference is ticket 80. The full runs, comparison and report are ticket 81.

## Acceptance criteria

- [ ] Manifests for IC-1 and IC-2 at paper size (H = 1,000, F = 100, 21-day month), with Table 1's values in the units of §6.1 and §8.1. Tests check the starting state against §6.1.
- [ ] Every row of §5 maps to a module and parameter in the manifest. Rules that cannot be expressed exactly are logged as deviations in `docs/docking/lengnick-2013/README.md`, with protocol and page references.
- [ ] The monthly price and wage rules compose with `adjusting_prices` (economist's comment on 63): price and wage change only by the monthly rules, never by the daily repricing. Tested.
- [ ] Experiment files for every label of §6.2 (`main`, `ic2`, `p6`, `p7h`, `p7c`, `p8`, `sens-S1` … `sens-S10`), seeded per §6.2 and recording ticket 67's series. A test runs each for a few months and finds the series.
- [ ] A short run of `main/0` is bit-identical on repeat and conserves money.
- [ ] `npm run check` compares a committed SHA-256 fingerprint of `main/0` at 1,000 + 6,000 months. It matches on Apple Silicon and on CI's Linux x86_64 runner.
- [ ] The wall time of `main/0` is recorded, with a measured estimate for ticket 81's full design.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
2. The user (2026-12-23): `qa` writes the clean-room reference from the paper, as in ticket 36; no request for Lengnick's Java source.
3. Audit (economist and reviewer, 2026-12-24; approved by the user). The 42 blocker is dropped: 42 is a general pattern report and Lengnick has no firm exit. Bit-identical results are required per environment; across platforms only for runs a fingerprint covers (protocol §1, ADR 0002). Name those runs before the replication starts.

4. Seams confirmed by the user at delivery (2026-12-27), as in ticket 36; the feature branch may be pushed so CI's Linux runner checks the fingerprint before the merge.
5. Fingerprint (user, 2026-12-27): `main/0` at full length (1,000 + 6,000 months) carries the cross-platform promise. All other runs are promised per environment only.
6. Split (user, 2026-12-27): 43 is the engine inputs, fingerprint and timing; 80 the clean-room reference; 81 the full runs, comparison and report. The original acceptance criteria moved to 81.
7. Compute (user, 2026-12-27): measure one paper-size run first; the user then decides ticket 81's schedule.

## Progress

## Comments

**Economist, re-triage of ticket 37 against the paper (2026-12-19):** The helicopter drop (p.113) must go through an authorised money-creation mechanism. Lengnick's Java source is available on request (fn 10, p.104) and would settle the open cost question better than a clean-room rewrite. The protocol's mapping table will list rules with no ticket yet: profit pro rata to money, the χ buffer, the emergency wage cut, reservation wages.

**Economist, review of 63 (2026-12-24):** sequential shopping (63) is reachable only through `adjusting_prices`, which also runs a daily labour market, owns `price` and `wage`, and reprices sellers after each market. Settle how Lengnick's monthly price and wage rules compose with it (property ownership); price percent 0 freezes the daily repricing.
