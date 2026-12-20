# 37: Docking protocol: Lengnick 2013, pre-registered

**Status:** resolved
**Level:** Light
**Blocked by:** none
**SRS:** 7.2, 7.3, 7.4, 6.2, 9.2, 9.3, 17.3, 2.2
**Test seams:** none
**Test command:** none (document)

## Goal

Transcribe Lengnick, M. (2013), "Agent-based macroeconomics: a baseline model", *Journal of Economic Behavior & Organization* 86, 102–120, into `docs/docking/lengnick-2013.md`. Do it before designing tickets 39–41, so each behaviour has a published source and docking validates the general modules.

The copy is at `docs/docking/sources/lengnick-2013.pdf`, which is git-ignored on purpose. PDF page = journal page − 101. Cite journal pages. Do not copy text or figures beyond short quotes.

Reading the PDF: the Read tool's `pages` parameter needs poppler, which is not installed. Reading the whole file works (19 pages).

Delivery note: this needs judgement. The Master should give it to `dev` or write it itself, not `helper`. The economist reviews.

## Where things are in the paper

- **Model:** §2, pp.104–109.
  - basic properties, network and time: §2.1, pp.105–106, Figs 1–2;
  - start of month (wages, hiring, prices, search, consumption plan): §2.2, pp.106–108, Fig 3;
  - day (purchases, production): §2.3, pp.108–109;
  - end of month (wages, buffer, profits, reservation wages): §2.4, p.109.
- **Parameters:** Table 1, p.110. Equations: Table 2, p.110. Size and run length: p.110.
- **Results:**
  - near-equilibrium, cycles: §3, p.111, Fig 4;
  - Phillips and Beveridge curves: p.112, Fig 5;
  - firm-size and price-change distributions: p.112, Fig 6;
  - GDP–price correlations and money circulation: p.113, Fig 7;
  - long-run neutrality: p.113, Fig 8;
  - short-run impulse responses: p.114, Fig 9;
  - butterfly effect: pp.114–116, Figs 10–12;
  - robustness: §6, pp.116–117, Figs 13–14.

## Earlier recall checked against the paper

- **Connections:** households keep exactly 7 type A (seller) connections and at most one type B (employer) connection (p.105). Table 1's n = 7 is a different parameter: the most firms a household asks per day (p.109).
- **Price search (corrected detail):** each month, with probability ψPrice = 0.25, a household compares one random connected firm with one unconnected firm. The unconnected firm is drawn with probability proportional to its number of employees. The household switches if the new price is at least ξ = 1% lower (p.107, Table 1).
- **Quantity search (new):** with probability ψQuant = 0.25, a household that was demand-constrained drops one of the constraining firms, chosen in proportion to how far each fell short, and connects to a new firm (p.107).
- **Hiring and firing:** inventory bands are i_lower = 0.25·d_old and i_upper = 1·d_old, where d_old is last month's demand (eqs 6–7, p.107; Table 1).
  - Below the lower band, the firm opens one vacancy at once.
  - Above the upper band, it fires one random worker with a one-month lag (p.107).
  - At most one hire or fire per month (fn 18).
- **Prices:** price bounds are 1.025·mc and 1.15·mc (eqs 8–9, p.107; Table 1).
  - When inventory is below the lower band and the price is below its upper bound, the firm raises the price.
  - When inventory is above the upper band and the price is above its lower bound, it cuts the price.
  - The step is fresh each time: p·(1 ± ν), ν ~ U[0, 0.02]. It is applied with probability θ = 0.75 (eq 10, p.107; Fig 3, p.108).
  - So θ applies only inside the band conditions; it is not an unconditional Calvo hazard.
- **Wages (confirmed):** each month, the wage rises if a vacancy went unfilled last month. It falls if all positions were filled throughout the last γ = 24 months. The step is w·(1 ± μ), μ ~ U[0, 0.019] (eq 5, pp.106–107).
- **Reservation wages:** cut by 10% after a month of unemployment. Raised to labour income whenever income exceeds them (p.109).
- **Job search:** unemployed households visit up to β = 5 random firms. Employed households search one firm a month: with probability π = 0.1 if satisfied, and with probability 1 if their wage is below the reservation wage (p.107).
- **Consumption (confirmed exactly):** monthly planned real consumption c = min((m/P)^α, m/P), with α = 0.9 (eq 12, p.108). P is the mean price of the household's 7 connected firms.
  - Daily demand is c/21. A household tries up to n = 7 firms until 95% of it is met. Remaining daily demand vanishes (pp.108–109).
- **Time and size:** 21 days to a month (p.105, Fig 1). Exactly 1,000 households and 100 firms. 6,000 months after a 1,000-month burn-in (p.110).
- **Production (new):** linear, λ = 3 goods per worker per day, added to inventory after the day's purchases (eqs 13–14, p.109).
- **End of month (new):** firms pay wages, keep a buffer χ = 0.1 of the wage bill, and pay out the rest (eq 15, p.109). The payout is pooled across all firms and shared among households in proportion to their money (p.109, fn 22).
  - A firm that cannot pay wages even from its buffer imposes an immediate wage cut on its workers. Cuts of 5% or more occur with probability 0.01 (fn 24).
  - No entry or exit. Money is a fixed stock, and how it originated is not modelled (p.110).
- **Results (confirmed):**
  - Employment ranges over 957–1,000 (unemployment 0–4.3%), and unsatisfied demand is below 0.03% in 95% of periods (p.111, Fig 4).
  - Cycles arise with no shocks (p.111).
  - Phillips and Beveridge curves appear as scatter plots only, with no slopes reported (p.112, Fig 5).
  - Firm size is right-skewed, skewness about 1.88 (p.112).
  - The share of firms changing price per month has median 9%, right-skewed, skewness about 0.47 (p.112).
  - Correlation of GDP with lagged prices: Fig 7.
  - Long-run neutrality: 50 runs with money multiplied by U[1,2]; after 50 years the price change tracks the money change on the 45° line and output is unchanged (p.113, Fig 8).
  - Short run: 2,500 paired runs with a 5% money shock. Peak +2.5% after 3 years in a recession, +1.4% after 4 years in a boom (p.114, Fig 9).
  - Robustness:
    - unemployment falls as the reservation-wage cut rises to about 20%, then flattens (p.116, Fig 13);
    - with θ > 0.25, unemployment is about 8 and unsatisfied demand about 0.0002 (p.117);
    - fewer than 5 connections break self-organisation (p.117, Fig 14).

## Ambiguities and the interpretation to propose

- **A1 Marginal cost is undefined.** Use mc = w / (21·λ), the wage per unit of monthly output under linear technology (pp.105, 109).
- **A2 d_old.** Proposed: units requested of the firm last month, including requests it could not meet. Run sensitivity against sales alone.
- **A3 Unemployed acceptance.** p.107 says a job is taken if it pays "higher than the household's currently received wage". Fn 25 (p.109) and §6 (p.116) imply w ≥ ω_h. Use w ≥ ω_h for the unemployed; the employed accept a strictly higher wage.
- **A4 Fig 3 typo.** The price-cut branch is labelled p > p_upper. Follow the text (p.107): cut while p > p_lower.
- **A5 Orphan parameter.** Table 1 lists φ = 0.25 under Households, the same glyph as the firm's inventory-band symbols. No household rule in §2 uses it. Record it as unused.
- **A6 Initial conditions are not given** (p.109). Pin explicit values. Require post-burn-in statistics to agree under a second, different initial condition.
- **A7 Price index and units.** Not defined. Use the unweighted mean of posted prices and also report a sales-weighted index. For the Phillips curve, use monthly ΔP: the axis scale in Fig 5 suggests monthly. Vacancies are open positions after the month's hiring decisions.
- **A8 Emergency wage cut.** Proposed: this month only, down to the firm's money divided by its workers. Check the frequency against fn 24.
- **A9 Profit shares.** Use households' money after all wages are paid.
- **A10 Order within a month.** Follow §2.2 → §2.3 ×21 → §2.4, in the order given in the text. Households are served daily in keyed random order (p.108).
- **A11 Goods unit.** (m/P)^α is not neutral to the choice of goods unit: consumption share = (m/P)^(α−1). The protocol must keep the paper's unit, 1 good with λ = 3 per worker-day. Integer subunits are for representation only.
- **A12 Money creation.** The helicopter drop (p.113) multiplies all money balances. It must go through an authorised money-creation mechanism, not a direct write.

## Statistics to pre-register (the protocol fixes tests, α and N)

- **P1:** near-equilibrium after burn-in. Report the mean and range of unemployment and the 95th percentile of relative unsatisfied demand, against p.111 and p.117.
- **P2:** Phillips curve. The correlation of monthly inflation with unemployment is negative in at least 95% of seeds.
- **P3:** Beveridge curve. Vacancies and unemployment are negatively correlated in at least 95% of seeds.
- **P4:** firm size is right-skewed (skewness > 0). Report it against 1.88.
- **P5:** the price-change frequency distribution is right-skewed. Report its median against 9%.
- **P6:** long-run neutrality. In the 50-run design of p.113, the slope of the price change on the money change has a CI containing 1, and the output slope has a CI containing 0.
- **P7:** asymmetry. With common random numbers (p.114), the mean output response over years 0–3 is larger after a recession shock than after a boom shock.
- **P8:** robustness directions. Unemployment is non-increasing in the reservation-wage cut over 0–20%. Self-organisation fails below 5 connections and for θ ≤ 0.25.
- **Reported only:** the Fig 7 correlation shape and the butterfly effect (Figs 10–11).

## Acceptance criteria

- [x] Rules, values, timing and results are transcribed with journal-page citations, and the economist reviewer confirms them.
- [x] Ambiguities A1–A12, and any new ones found, each have an interpretation and, where marked, a sensitivity run.
- [x] A mapping table sends each Lengnick rule to an EconLab module and parameter. Rules with no ticket are listed for the Master to draft tickets: profit pro rata to money, the χ buffer, the emergency wage cut, reservation-wage updates, the firing lag, and vacancy-driven wages if ticket 39 does not take them.
- [x] P1–P8 are pre-registered with tests, α, seeds, burn-in and the length of each run.
- [x] Every non-integer function has a fixed-point plan: x^0.9, the multiplicative random steps, c/21, proportional shares and selection, and the percentage thresholds. f64 `powf` is not guaranteed bit-identical across platforms, which would break ADR 0002 and ADR 0013. Rounding remainders are carried or assigned by keyed random, never to the lowest index.
- [x] The protocol copies no text or figures beyond short quotes, and the PDF stays out of git.

## Decisions

1. Docking target approved by the user (2026-12-18).
2. Triage by the economist on the user's delegation (2026-12-18), from the roadmap in `docs/research/2026-12-18-econlab-assessment.md` §6.
3. Re-triaged and approved by the economist on the user's delegation (2026-12-19). The paper is now at `docs/docking/sources/lengnick-2013.pdf`, it is the right paper, and it is readable. Every recalled rule holds; the details are corrected above with page references. Table 1 gives every parameter. The gaps (marginal cost, initial values, price index, an orphan φ) are ordinary docking ambiguities, resolved by stated interpretation and sensitivity. Nothing needs the user. Optional, and bearing on ticket 43: the author's Java source is "available upon request" (fn 10, p.104). It would be a stronger distributional reference than a clean-room rewrite.

## Progress

- Protocol written to `docs/docking/lengnick-2013.md` by `dev`. It corrects the recall above (C1–C9) and adds ambiguities N1–N13.
- The economist found 4 blocking issues: the ΔP scale is ×10⁻³ and so can be docked, the emergency wage overdrew, the quantity-search replacement draw was unspecified, and the x^0.9 oracle tolerance was too tight. All were fixed, then re-checked and approved (2026-12-20).
- Rulings: A8 keeps a lasting cut, with S4 as its sensitivity run. P1 band (a) is tightened to 4–16. P8 thresholds are accepted. A test must show modules triggering monthly within a daily calendar before ticket 39 (no-ticket item 13).
- Still open for the user: whether to ask the author for the Java source (bears on ticket 43).
