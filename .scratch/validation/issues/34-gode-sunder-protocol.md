# 34: Docking protocol: Gode and Sunder 1993, pre-registered

**Status:** needs-info
**Level:** Light
**Blocked by:** none
**SRS:** 9.1, 9.2, 17.3, 2.2
**Test seams:** none
**Test command:** none (document)

## Goal

Write `docs/docking/gode-sunder-1993.md` before any code. It transcribes the supply and demand schedules, the trader and market rules, the periods and the published tables, with page and table references. It lists every ambiguity with the interpretation chosen, and fixes the success criteria S1–S4 (tests, α, margins, N, corrections).

**Needs the user:** a copy, saved as `docs/docking/sources/gode-sunder-1993.pdf`, of Gode, D. K., Sunder, S. (1993), "Allocative efficiency of markets with zero-intelligence traders", *Journal of Political Economy* 101(1). The economist has no web access and is unsure of several details (marked † below).

What the economist recalls:

- Confident: ZI-U traders bid and ask uniformly on 1..200. ZI-C buyers bid uniformly on 1..value; ZI-C sellers ask on cost..200.
- Uncertain †: five supply and demand designs with 6 buyers and 6 sellers, each holding several units; a new bid or ask is accepted only if it improves on the standing one; a cross trades at the standing order's price, and the book clears after each trade; periods of about 30 seconds, 6 periods per session; ZI-C efficiency about 97–99%, ZI-U lower and varying by market (roughly 48–90%).
- Known follow-up: Cliff and Bruten (1997 †) found ZI-C convergence depends on symmetric supply and demand.
- A toy run showed the period-ending rule decides the result (ZI-C efficiency 87.8% at 100 iterations per period, 98.4% at 1,000), so the protocol must pin it from the paper or flag it for a sensitivity run.

Success criteria to pre-register:

- **S1 (verification):** hand-worked micro-markets match exactly, and ZI-C never trades at a loss.
- **S2 (relational equivalence, Axtell et al. 1996):** in every market, ZI-C efficiency beats ZI-U: one-sided paired Wilcoxon signed-rank on 1,000 periods with common random numbers, α = 0.01/5. Likewise ZI-C trade prices deviate less from the equilibrium price (RMSD over the last third of trades).
- **S3 (against the paper):** for each market and trader type, the published mean lies inside EconLab's 99.9% predictive interval (Bonferroni over 10 cells) for a mean of the paper's sample size, from 10,000 resamples. Reported, not a CI gate.
- **S4 (distributional equivalence):** against an independent TypeScript implementation written clean-room by `qa` from the protocol alone: TOST on mean efficiency per cell, margin ±0.5 percentage points, α = 0.05, N = 2,000. A two-sample KS test at α = 0.01 as a diagnostic. Every mismatch is explained, never tuned away.

## Acceptance criteria

- [ ] The transcription cites page and table for every value, and the economist reviewer confirms it.
- [ ] The period-ending rule is pinned, or flagged for a sensitivity run.
- [ ] Efficiency is defined as an exact integer ratio.
- [ ] S1–S4 are fixed with tests, α, margins, N and corrections.
- [ ] Any later change to the protocol is logged as a deviation, with its reason.

## Decisions

1. Docking target approved by the user (2026-12-18).
2. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.

## Progress
