# 34: Docking protocol: Gode and Sunder 1993, pre-registered

**Status:** resolved
**Level:** Light
**Blocked by:** none
**SRS:** 9.1, 9.2, 17.3, 2.2
**Test seams:** none
**Test command:** none (document)

## Goal

Write `docs/docking/gode-sunder-1993.md` before any code. It transcribes the supply and demand schedules, the trader and market rules, the periods and the published tables, with page and table references. It lists every ambiguity with the interpretation chosen, and fixes the success criteria S1–S4 (tests, α, margins, N, corrections).

Source: Gode, D. K., Sunder, S. (1993), "Allocative efficiency of markets with zero-intelligence traders: market as a partial substitute for individual rationality", *Journal of Political Economy* 101(1), 119–137. The JSTOR copy is at `docs/docking/sources/gode-sunder-1993.pdf`, which is git-ignored on purpose. PDF page = journal page − 117 (PDF page 1 is the JSTOR cover). Cite journal pages. Do not copy text or figures beyond short quotes.

Reading the PDF: the Read tool's `pages` parameter needs poppler (`pdftoppm`), which is not installed. Reading the whole file without `pages` works (20 pages).

Delivery note: digitising the figures and checking them needs judgement. The Master should give this to `dev` or write it itself, not `helper`. The economist reviews.

## Where things are in the paper

- **Model:** traders on p.121 (§I); double-auction rules on p.122 (§II); ZI-C and ZI-U on p.123.
- **Parameters:** five markets on pp.123–125 (§III). The schedules are the left panels of Figs 1–5 (pp.124, 125, 126, 127, 128). Human sessions used slightly different schedules (fn 3, p.124). Transcribe the ZI panels (top and middle) only.
- **Results:**
  - prices: Figs 1–5 (right panels); Fig 6 (p.130, RMSD against transaction sequence); Table 1 (p.131, regression of RMSD on sequence number for ZI-C).
  - efficiency: definition on p.131; Fig 7 and Table 2 on p.132; text on p.133.
  - profit dispersion: Fig 8 and Table 3 on p.134; definition in fn 9, p.133.
  - Spearman correlations: fn 5, p.131.

## Earlier recall checked against the paper

- **Confirmed:** ZI traders draw integer prices uniformly on 1..200 (p.121). ZI-C bids lie on 1..value and asks on cost..200 (p.123). ZI-U ignores values and costs (p.123).
- **Confirmed:** 12 traders, 6 buyers and 6 sellers (p.122; "12 identical ZI traders", p.121). Each holds "one or more" units, not necessarily several. Each trader must trade unit i before unit i+1 (p.122). Endowments are the same in every period (p.123). There are five markets (p.123).
- **Not stated (was †):** "a new bid or ask is accepted only if it improves on the standing one". The paper says only that buyers "can subsequently raise the bid" (p.122). This is now ambiguity A2.
- **Confirmed:** each bid, ask and trade is for one unit. A trade cancels all unaccepted bids and asks. When a bid and an ask cross, the price is the earlier of the two (p.122).
- **Confirmed:** six periods of 30 seconds for machine traders, and 4 minutes for humans (p.122).
- **Corrected:** equilibrium prices range from 69 (market 2) to 170 (market 4), and volumes from 6 (market 3) to 24 (market 1) (pp.123–124). Every market has a unique equilibrium price (p.124). Market 5 puts several traders' units just beyond the equilibrium (p.125, fn 4).
- **Confirmed, now exact:** Table 2 (p.132), mean efficiency in %:
  - ZI-U: 90.0, 90.0, 76.7, 48.8, 86.0
  - ZI-C: 99.9, 99.2, 99.0, 98.2, 97.1 (average 98.7, p.133)
  - Human: 99.7, 99.1, 100.0, 99.1, 90.2 (97.9 over 29 periods, p.133)
- **New:** ZI-U efficiency is constant across periods, because ZI-U always trades the maximum possible number of units (p.131). Each Table 2 value is a mean over the 6 periods of one session (Fig 7, p.132). Periods are i.i.d. (Fig 7 caption).
- **New:** Table 1 (p.131), ZI-C slope of RMSD on sequence number, β (s.e.), R²:
  - market 1: −.64 (.10), .60
  - market 2: −.61 (.08), .66
  - market 3: −1.23 (.60), .41
  - market 4: −3.59 (.52), .79
  - market 5: −.83 (.14), .65
- **New:** Table 3 (p.134), RMS difference between actual and equilibrium profits:
  - ZI-U: 225.48, 253.12, 90.54, 363.80, 156.28
  - ZI-C: 28.53, 49.81, 15.90, 60.47, 19.07
- **Outside the paper:** Cliff and Bruten (1997) is not cited in it. The economist recalls "Zero is not enough", HP Labs report HPL-97-141. This is unverified: cite it only after checking.
- **The crucial gap:** the paper gives the schedules only as graphs. No table of unit values exists. They must be digitised from Figs 1–5 and checked as below.

## Ambiguities and the interpretation to pre-register

- **A1 Schedules.** Digitise each trader's integer unit values and costs from the ZI panels of Figs 1–5. Check them against:
  - (a) the equilibrium prices and volumes stated on pp.123–124, plus those read from the figures;
  - (b) the ZI-U row of Table 2. ZI-U trades every unit and its efficiency is constant (p.131), so that row is fixed by the schedules. Each market must reproduce it to 0.1 pp;
  - (c) the length of the ZI-U curves in Fig 6, which shows trades per period.

  Any residual is logged as a deviation. Never adjust schedules to fit ZI-C results.

  The figures do not show which trader holds which step. Record the split chosen and why. It matters for Table 3 but not for efficiency.
- **A2 Improvement rule.** A bid not above the standing bid, or an ask not below the standing ask, is ignored. This reads "raise the bid" (p.122) as the usual improvement rule. The trader's turn is used up.
- **A3 Out-of-range ZI-C draws.** The paper says invalid orders were "ignored", then that the support "was restricted" (p.123). These are not equivalent: wasted turns change how often each side submits. Use restricted support, following the paper's own conclusion on p.123, and record the alternative.
- **A4 Who submits next.** The asynchronous Market-2001 machine traders (p.121) are not specified. Each step picks one trader uniformly, by keyed random, from all traders with units left. Traders who have finished leave the market.
- **A5 Period end.** Thirty wall-clock seconds cannot be translated into steps. The paper chose periods "to allow sufficient time for trading" (p.122), and ZI-U always traded every unit (p.131). Primary rule: the period ends when no feasible trade remains. Under ZI-C, that means no remaining buyer's next value is at least some remaining seller's next cost. Under ZI-U, it means one side has no units left. A safety cap of 100,000 submissions applies, and the run reports whether it was ever hit. Sensitivity: caps of 100, 300, 1,000 and 3,000 submissions, reported in ticket 36. A toy run gave ZI-C 87.8% at 100 and 98.4% at 1,000.
- **A6 Equilibrium price for RMSD and profits.** Use the unique price the paper reports (p.124). Where a figure shows a flat overlap, take its integer midpoint and record it.
- **A7 Efficiency** = realised surplus / maximum surplus (p.131), stored as an exact ratio of integers. It can be negative under ZI-U (p.132).

## Success criteria to pre-register

- **S1 (verification):** hand-worked micro-markets match exactly. ZI-C never trades at a loss.
- **S2 (relational equivalence, Axtell et al. 1996):** common random numbers, 1,000 periods per cell, one-sided paired Wilcoxon signed-rank test, α = 0.01/5 within each relation. In every market:
  - (a) ZI-C efficiency beats ZI-U (Table 2);
  - (b) ZI-C trade prices deviate less from the equilibrium price, measured as RMSD over the last third of trades (Figs 1–6);
  - (c) ZI-C profit dispersion is below ZI-U's, using fn 9's measure (Table 3).

  Reported but not a gate: the ZI-C RMSD regression slope is negative in each market (Table 1).
- **S3 (against the paper):** for each market, the published ZI-C mean in Table 2 lies inside EconLab's 99.9% predictive interval (Bonferroni over 5 cells) for a mean of n = 6 periods, from 10,000 resamples. Reported, not a CI gate. The ZI-U row is the A1 transcription check, not part of S3.
- **S4 (distributional equivalence):** compare against an independent TypeScript implementation that `qa` writes clean-room from the protocol alone. TOST on mean efficiency per cell, margin ±0.5 percentage points, α = 0.05, N = 2,000 periods. A two-sample KS test at α = 0.01 is a diagnostic only. Every mismatch is explained, never tuned away.

## Acceptance criteria

- [x] Every value cites a journal page and figure or table. The digitised schedules are listed per trader and unit as integers. They pass the A1 checks, and especially reproduce the ZI-U row of Table 2 to 0.1 pp, or the residual is logged as a deviation.
- [x] Ambiguities A1–A7, and any new ones found, are each stated with the interpretation chosen and its page reference.
- [x] The period-ending rule is pinned as in A5, with its sensitivity runs listed.
- [x] Efficiency is defined as an exact integer ratio. Profit dispersion follows fn 9, p.133.
- [x] S1–S4 are fixed with tests, α, margins, N and corrections.
- [x] The protocol copies no text or figures beyond short quotes, and the PDF stays out of git.
- [x] The economist reviewer confirms the transcription.
- [x] Any later change to the protocol is logged as a deviation, with its reason.

## Decisions

1. Docking target approved by the user (2026-12-18).
2. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
3. Re-triaged and approved by the economist on the user's delegation (2026-12-19). The paper is now at `docs/docking/sources/gode-sunder-1993.pdf`, it is the right paper, and it is readable. Recall is checked above with page references. The one material surprise is that the schedules exist only as graphs. Digitising them is standard docking practice and can be checked against the paper itself: the ZI-U row of Table 2 is fixed by the schedules (p.131). So the ZI-U row becomes a transcription check, and S3 tests the five ZI-C cells. The improvement rule (A2) and the period end (A5) are pinned from the text, with A5's sensitivity reported. Nothing needs the user. Optional: the user may ask the authors for the original Market-2001 schedules. If obtained, they replace the digitised values and the change is logged.

## Progress

- 2026-12-20: `dev` wrote `docs/docking/gode-sunder-1993.md`. All five markets reproduce the ZI-U row of Table 2 to 0.1 pp (by construction in markets 3–5, where it broke pixel ties) and Fig 6's ZI-U trade counts. Digitisation choices are logged as D1–D5. The ZI-U profit-dispersion mismatch in markets 1 and 5 is logged as D6, open and not a gate. New ambiguities A8–A15 were added.
- 2026-12-20: The economist found one blocking error, now fixed: the trader split changes ZI-C efficiency, not only Table 3. This corrects this ticket's A1 (protocol C6), and R1 now reports ZI-C efficiency and S3 for each split. The economist approved the fixes and confirmed the transcription.
