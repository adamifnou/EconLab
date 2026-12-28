# 94: Docking protocol: Wright 2005, pre-registered

**Status:** ready-for-agent
**Level:** Light
**Blocked by:** none
**SRS:** 17.3, 6.2, 9.2, 2.2
**Test seams:** none
**Test command:** none (document)

## Goal

Transcribe Wright, I. (2005), "The social architecture of capitalism", *Physica A* 346, 589–620, into `docs/docking/wright-2005.md` before any code. The copy is at `docs/docking/sources/02-wright-2005-social-architecture/wright2005.pdf` (git-ignored). Cite journal pages. Follow the structure of `docs/docking/lengnick-2013.md`.

## Where things are in the paper (economist, 2026-12-28)

- **Model:** rules pp.590–597; sizes p.598 (N = 1,000 actors, M = 100,000 coins never created or destroyed, wages 10–90). Each month has N activations drawn with replacement. An activated actor a runs H1 if unemployed (an employer chosen in proportion to wealth), E1 (a random other actor b spends into the market pool V), M1 if a worker or capitalist (revenue drawn from V to the employer), and F1 and W1 if an employer (fire, then pay wages). See the triage comment for exact conditions.
- **Results:** class shares (Fig 1, p.599), firm-size power law (Fig 2, p.600), firm deaths a month (p.602), recession lengths (Fig 6, p.605), profit share (Fig 7, p.606), income (Fig 8, p.608), wealth (Fig 9, p.609), profit rate (Fig 10, p.611).

## Acceptance criteria

- [ ] The model is transcribed rule by rule with page references, including the order of the steps within an activation.
- [ ] Ambiguities are listed with the interpretation chosen and, where it matters, a sensitivity run. Known so far: whether an unemployed actor can draw itself as employer under H1 (H = C ∪ U includes itself), and whether the spend and revenue draws are whole numbers.
- [ ] Mapping to EconLab: each rule against an existing module, or listed as missing (input to ticket 95). Mechanisms stay general and opt-in; Wright's values are one parameterisation.
- [ ] Run design: seeds (keyed labels as in Lengnick §6.2), burn-in, run length, number of runs.
- [ ] Pre-registered statistics, each with its test and pass band, for: class shares (71.2% workers, 12.3% capitalists, 16.6% unemployed), firm-size exponent (α ≈ 1.038), firm deaths (about 18 a month), recession-length λ ≈ 1.22, profit share ≈ 0.45, income Pareto α ≈ 1.3, wealth (exponential slope ≈ 0.017, Pareto tail α ≈ 1.4), profit rate (mean 80.5%, median 64%). Every figure is checked against the paper before it is written.
- [ ] Approved by the economist, then frozen; later changes are dated amendments.

## Comments

**Raised (Master, 2026-12-28)** on the user's request, from the economist's feasibility review (`docs/docking/candidates.md`, rank 1). Delivery note: this needs judgement. Give it to `dev` or write it as the Master, not `helper`; the economist reviews.

**Economist triage (2026-12-28):** Ready-for-agent, Light. Corrections: (1) N=1,000, M=100,000 and w=[10,90] come from p.598, not pp.590–597. (2) E1 spends from a consumer b drawn uniformly from A∖{a}, not from the active actor (p.593). H1 runs only if a is unemployed and hires only if m_c > ⟨w⟩=50, strictly (p.592). M1 runs if a is a worker or a capitalist (p.594). F1 and W1 run only if a is an employer (pp.595–596). If m_a < w, W1 draws w from 0..m_a (p.596). (3) The paper gives money as m_i ∈ R+ (p.590), so whole coins is a deviation. Sensitivity: 1 coin = 100 units (M=10⁷, wages 1,000–9,000). Add these ambiguities: c=a (e_i≠i on p.590 rules out self-hire, so choose no hire or a redraw from H∖{a}); u = |W_a| − ⌊m_a/⟨w⟩⌋ (written 2m_a/(w_a+w_b) to stay in whole numbers); the order of W1's payroll (keyed random, not by id, because later employees get the fallback); Σ_H m = 0 means no hire; the conservation identity is Σm_i + V = M; firm size is employees only (Fig 2) or includes the owner (eq 9, p.613); a firm that dies and is re-founded within one year (profit rate). (4) Statistics: class shares 71.2/12.3/16.6% are means of 712.0/123.0/166.0 with sd 72.7/34.0/52.1, measured yearly (Fig 1, p.599). α=1.038 is an OLS fit on the log–log histogram over 15 years (Fig 2, p.600); register that estimator and add MLE as a secondary. Firm deaths: 18 a month, 216 a year against 123 firms (p.602), lognormal (Fig 4, p.603). Recessions use 500 years and last 1–4 (p.604). The −1.22 is the slope; the paper's 'λ is the average duration' is inconsistent, because e^−1.22=0.295 gives a mean of 1/(1−0.295)=1.42. Register the slope. Profit share 0.45, wage share 0.55, median wage/profit ratio 1.23 (Fig 7, p.606). Income: Pareto α=1.3 (Fig 8d) and Gibrat β=1.42 (Fig 8c), knee near P=0.1 (pp.607–608). Wealth: λ=0.017 is fitted to workers' money only (Fig 9c) and α=1.4 to capitalists' money only (Fig 9d, p.609). 'λ=M/N=0.01' is a typo for N/M. Profit rate 80.5%/64% is capital-weighted, p_i=100(r_i/w_i−1), firms trading at year end, firms with w_i=0 excluded (Fig 10, p.611). Cross-check: Σr/Σw=1.805 gives a wage share of 0.554, matching 0.45. Add Laplace firm growth (Fig 3, p.601) and GDP growth (Fig 5, p.604, 500 years) as shape tests, and the growth-σ-vs-size failure (p.602) as a predicted non-replication. (5) The paper analyses one run of 100 years, 500 for GDP and recessions, with no burn-in (p.598). Register multi-seed runs, the paper's value graded against the engine's seed range, a burn-in plus a no-burn-in sensitivity, and keyed labels `wright-2005/<run>/<i>`. One EconLab tick is one Wright month.
