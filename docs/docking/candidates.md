# Docking candidates

Ranked by doability (economist, 2026-12-28, three reviews of the papers in `docs/docking/sources/NN-*/`, which is git-ignored). Gode and Sunder (1993) is docked; Lengnick (2013) is in progress. "Phase 3" means it waits for the accounting ADR and ticket 44 (balance sheets, credit).

Every docking logs as deviations the fixed-point form of learning variables (margins, rule strengths, private prices): the crates hold no floats.

| # | Paper | Difficulty | Tickets | Phase 3 | Targets and notes |
|---|---|---|---|---|---|
| 1 | Wright (2005), "The social architecture of capitalism", Physica A | easy–moderate | 3–4 | no | Conserved whole coins. Class shares 71.2/12.3/16.6% (Fig 1), firm-size power law α 1.038 (Fig 2), about 18 firm deaths a month, recession length λ 1.22 (Fig 6), profit share 0.45 (Fig 7), income Pareto 1.3 (Fig 8), wealth (Fig 9), profit rate (Fig 10). Tickets 94–97. |
| 2 | Cliff (1997), ZIP traders, HP Labs HPL-97-91 | moderate | ~3 | no | Builds on Gode-Sunder's `double_auction`. Folder 01 holds 2008 lecture slides: the report itself is needed for targets. |
| 3 | Gintis (2007), "The dynamics of general equilibrium", EJ, part (a) | moderate | ~3 | no | Scarf barter economy with private prices; prices converge to 40:20:1 (Fig 3); public-price shares (Fig 4). |
| 4 | Howitt and Clower (2000), "The emergence of economic organization", JEBO 41 | moderate | 5–8 | no | Shops and money emerge from barter. Folder 06 holds WorkSim by mistake; verdict from memory until the paper is in. |
| 5 | Kirman and Vriend (2001), Marseille fish market | hard | 5–6 | no | Classifier learners, perishable goods, outside buyer and seller. Gaps in the spec; one published run, so targets are bands. |
| 6 | Dawid, Gemkow, Harting and Neugart (2009), skill upgrading and spatial labour frictions, JASSS 12(4) | hard | 10–14 | one overdraft mechanism | Two regions, commuting cost; output Table 4. The file in folder 12 is this paper, not the 2013 one. |
| 7 | Assenza, Delli Gatti and Grazzini (2015), JEDC 50 | hard | 10–14 | yes | Table 4 volatilities and autocorrelations; Table 5 ablations. No code. |
| 8 | Delli Gatti et al. (2011), CATS | hard | 12–18 | yes | From memory; folder empty. Mostly qualitative targets. |
| 9 | Caiani et al. (2016), benchmark AB-SFC, JEDC 69 | very hard | 15–20 | yes | The authors' Java (JMAB); exact balance-sheet and flow matrices (Tables 1–2) and many statistics. The strongest dock. |
| 10 | Trimborn et al. (2018), SABCEMM: Cross, then Harras | very hard | 5+ | no | A software paper: code-to-code only against the authors' C++. |
| 11 | Dosi, Fagiolo and Roventini (2010), K+S, JEDC 34 | very hard | 20–30 | yes | The best statistical targets (Tables 2–6). |
| 12 | Kant, Ballot and Goudet (2020), WorkSim, JASSS 23(4) | very hard | 20+ | no | Incomplete spec; the authors' code is a precondition. |
| 13 | Gintis (2007), part (b), 10-sector economy | very hard | 8+ | yes | No code; the author has died. |
| 14 | Glielmo et al. (2025), BeforeIT.jl (Poledna et al. 2023) | very hard | 30–45 | yes | Open code and data (Apache-2.0); floats throughout; code-to-code. |
| 15 | Dawid et al. (2016), Eurace@Unibi | very hard | 35–50 | yes | The EULA forbids porting: clean-room only. Weak targets. |

**Excluded:** Baldauf (2023), sfctools. It publishes no model results. Its three-agent loan flow matrix (p.5) is a ready fixture for ticket 44.

**Files to replace in `docs/docking/sources/`:** 01 (needs HPL-97-91), 06 (needs Howitt and Clower), 11 (empty).
