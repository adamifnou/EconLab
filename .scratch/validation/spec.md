# Validation: docking published models, towards a publishable tool

**Status:** agreed (economist on the user's delegation, 2026-12-18)
**Source:** `docs/research/2026-12-18-econlab-assessment.md` §6, and the economist's triage of 2026-12-18.

## The need

By the end of all phases EconLab must be a publishable tool, robust enough to dock (replicate) a published economic model. Real economists will check its work, and it will be used to inform policy, so every claim must be reproducible, documented and tested against a pre-registered criterion.

## Docking targets

1. **Gode and Sunder (1993), zero-intelligence traders in a double auction.** It can be specified precisely, works in whole numbers (prices 1..200), needs nothing from Phase 3, and tests the claim that the institution, not the agents' intelligence, does the work.
2. **Lengnick (2013), a baseline macro agent-based model.** It comes after Phase 3's behaviour tickets. Its rules are transcribed first (ticket 37), so tickets 38–41 are designed against a published source.

Success is pre-registered before any code (tickets 34 and 37): verification, relational equivalence (Axtell et al. 1996), comparison with the published numbers, and distributional equivalence against a clean-room reference. Every mismatch is explained, never tuned away.

## Delivery order

1. Phase 2 close: 26, 28, 27. (29 whenever convenient.)
2. Docking 1: 32, 33, 34, 35, 36.
3. Phase 3 behaviours, against Lengnick: 37, 38, 39, 40, 41, then 30, then 42.
4. Docking 2: 43.
5. Accounting: 44.

Deferred: 31 (Phase 5). Left out for now: scale work, several goods, banking beyond 44, rules that see more (W5), global sensitivity analysis, calibration and out-of-sample validation, the publication package (CITATION.cff, DOI), and Phase 4.

## Decisions waiting for the user

1. ~~Bring three Phase 5 items forward into Phase 3.~~ **Approved by the user, 2026-12-18.** SRS §22 amended.
2. ~~Docking targets.~~ **Approved by the user, 2026-12-18:** Gode and Sunder (1993), then Lengnick (2013).
3. **The papers:** the user is getting them. They go in `docs/docking/sources/` (kept out of git; see its README); tickets 34 and 37 can start once they are there.
4. Ticket 41: which household spending rule, and how it combines with `need`.
5. Ticket 43: whether to pay for a clean-room macro reference implementation.
6. Ticket 44: the Phase 3 accounting ADR.
7. **Publication:** the venue (for example JOSS for the software, JASSS or *Computational Economics* for methods), the license, a DOI archive, amending ADR 0002 if Linux results match, and the Phase 5 calibration economy and data.
