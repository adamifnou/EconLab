# 93: Exploratory runs on the idle-firm trap, reported apart from the main result

**Status:** needs-triage
**Level:** Standard (reference options and new reported figures; raise to Critical at triage if an engine mechanism must change)
**Blocked by:** 81 (the main result is fixed and reported first)
**SRS:** 17.3
**Test seams:** to be agreed at triage. Likely `tools/docking/lengnick/reference.test.ts` (one option per run, default off, today's behaviour with it off) and the runner's metrics tests for the two new figures.
**Test command:** `npm run test:lengnick` while iterating; `npm run check` once

## Goal

Under the protocol's final rules the paper is not reproduced (`docs/docking/lengnick-2013/pilot.md`, third run). The economist's review of third-party code (2026-12-28; kept locally in the git-ignored `docs/docking/sources/lengnick-2013-leads/`) points to one mechanism our protocol never names. A firm with no workers loses its customers and its expected demand falls to 0. It then never posts a vacancy, and under N5 and N13 it can never be drawn as a seller again. It stays idle for good. The same state predicts the pilot's 17-fold fall in the lowest wage and most of its excess price changes.

Test that account with runs labelled **exploratory, not pre-registered**. They are reported after and apart from ticket 81's main result and change nothing in it.

## Runs

Each run changes one rule only, from the primary rules, on the pilot's seeds and windows (IC-1, 600 months, 150–300 and 450–600).

| Run | Change | Source of the reading |
|---|---|---|
| S8 | size-proportional weight = employees + 1 (pre-registered) | protocol §7.9 |
| S10 | uniform draw in quantity search (pre-registered) | protocol §7.9 |
| E1 | uniform draws in both price and quantity search | student code (Essex EC910), newwayland |
| E2 | a quit leaves no vacancy; a hire decision and a pending fire notice cancel each other | newwayland, alinnen94 (quits only) |
| E3 | an employed worker accepts any job paying more than the current wage | student code, alinnen94, newwayland |
| E4 | a firm with zero workers always posts one vacancy | alinnen94 (no basis in the paper's text) |
| E5 | d_old counted before the household's affordability cap | student code, alinnen94 (low priority) |

## Reported figures, new

- The share of firms changing price, among firms with at least one worker only.
- Idle firm-months split by d_old = 0 and d_old > 0.

## Acceptance criteria

- [ ] The economist triages: which runs go in the reference only and which also need the engine, and the order (S8 and S10 first, since they already exist).
- [ ] Each E-run is an option of the reference, default off, with hand-example tests, and today's behaviour with it off. The base manifests, the `main/0` fingerprints and every pre-registered label stay byte-identical.
- [ ] The two new figures are reported for the primary rules and for every run.
- [ ] A section of the results report, headed as exploratory and not pre-registered, gives each run's six settle-test figures next to the primary rules, with no verdict on the paper.
- [ ] No run becomes a primary rule from these results. A change of rules needs the paper's text or the author's word, by dated amendment (see ticket 43's comment on fn 10 and the request for the original code).

## Comments

**Raised (Master, 2026-12-28)** from the economist's two reviews of third-party material, on the user's request. None of the sources is the author's work:
- github.com/newwayland/baseline-economy: a Python transcription with no reproduced figures.
- Java model with the ACEFINMOD PDF: a University of Essex MSc lab exercise (EC910), unfinished.
- sim4edu.com: the OESjs port by Nardin and Wagner (2018). Its page says the original is about 2,100 lines of Java.
- github.com/alinnen94/lengnick-macro-model: a Mesa port of the student code, one seed, unemployment about 90–130.
