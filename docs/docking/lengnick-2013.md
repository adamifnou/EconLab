# Docking protocol: Lengnick (2013), pre-registered

Ticket 37. Status: approved by the economist reviewer (2026-12-20), frozen. Later changes are dated amendments at the end, never silent edits.

Page numbers are journal pages of the paper (PDF page = journal page − 101). Quotes are short. Equations and tables are described in words, not copied.

## 1. Source and scope

- **Paper:** Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", *Journal of Economic Behavior & Organization* 86, 102–120.
- **Local copy:** `docs/docking/sources/lengnick-2013.pdf`. It is git-ignored on purpose (`.gitignore`, line 14). Do not commit it.
- **Author's code:** Java, "available upon request" (fn 10, p.104). It would be a stronger reference for distributions than a clean-room rewrite. Ticket 43 decides whether to ask.
- **What this document is:** a transcription of the model, the published results, the gaps in the paper and how we fill them, a map to EconLab modules, the pre-registered tests, and the fixed-point plan.
- **What it is not:** a replication. Ticket 43 builds the manifest and runs these tests.
- **Environment:** results are bit-identical per environment (ADR 0002), not across platforms. Floats appear only in derived statistics (ADR 0013).

### Corrections to the ticket's recall

The paper agrees with the ticket on every rule and parameter. These details differ or need care.

| # | Ticket said | Paper says |
|---|---|---|
| C1 | Employment ranges 957–1,000 | Only for a 50-year subperiod that was plotted (fn 28, p.111). Fig 5's axis reaches about 45 unemployed over the whole run. |
| C2 | Cuts of 5% or more occur with probability 0.01 (fn 24) | Correct, but these are frequencies the author observed (0.01 for 5% or more, 0.006 for 10% or more), not parameters (p.109). The denominator is not given. |
| C3 | Robustness: Fig 13 on p.116, Fig 14 on p.117 | The text is on pp.116–117. Fig 13 is printed on p.117 and Fig 14 on p.118. |
| C4 | Wage and ω acceptance rule | p.107 also states it directly for unsatisfied employees: they seek a job "that satisfies w_f ≥ ω_h". This supports A3. |
| C5 | Firm size is measured in employees | Only for the search draw (p.107). Fig 6's firm-size axis is labelled "in demand" (p.112). P4 therefore uses demand. |
| C6 | Fig 7 holds the GDP–price correlation | Correct. The text on p.112 calls it "Fig. 6", a typo. |
| C7 | θ ≤ 0.25 fails | The text says "as long as θ > 0.25" the economy is stable (p.117). Fig 14 shows the break near 0.25. The exact value 0.25 is not tested. |
| C8 | Table 1's φ = 0.25 is an orphan | Confirmed from the page image: it sits under Households, with the same glyph and value as the firm's lower inventory factor. No household rule uses it. |
| C9 | Unsatisfied demand "0.0002" | No unit given. Fig 4 gives 0.03% for the 95th percentile, so 0.0002 is read as a fraction (0.02%). The unsatisfied-demand axes of Figs 13–14 print "×10³". The minus sign was lost in the PDF text: read as ×10⁻³. Fig 6 shows the same loss: its density peaks at 1.4×10³ over a 0–5,000 range, which is impossible as ×10³. |

## 2. Model transcription

### 2.1 Structure, time, network (pp.104–106)

- Fixed populations: H households and F firms, infinitely lived, no entry or exit (p.105). Paper size: H = 1,000, F = 100 (p.110).
- Two agent types only. No government, no central bank (p.105).
- Time: a day is the base unit. 21 days make a month (Fig 1, p.105). Goods are bought daily. Labour is bought monthly.
- Each household has exactly 7 type A links (to sellers) and at most one type B link (to its employer). The unemployed have none (p.105).
- Firms have unlimited links of both types. A household can buy from its own employer (p.105).
- The network is fixed in the short run and rewired over time (p.105).
- Household state: money m_h and reservation wage ω_h. Labour supply is one unit, inelastic (p.106).
- Firm state: money m_f, inventory i_f, price p_f, wage w_f (p.106).
- Knowledge is local. A household knows the prices of its 7 sellers and its employer's wage. A firm knows no competitor's price or wage (p.106).
- ω_h is a claim, not a floor: a household may work below it (p.106).
- Money is the sum of all balances. It is an exogenous fixed stock. How it came to exist is not modelled (p.110, fn 27).
- Money moves only through transactions and the stated end-of-month flows (eqs 1–4, p.106). Balances never go negative.

### 2.2 Start of a month (pp.106–108, Fig 3 on p.108)

Order in the text: firms decide, then households search, then households plan consumption.

**Firms: wage (eq 5).**
- Raise w_f if a position was offered last month and no worker was found (p.106).
- Lower w_f if all positions were filled throughout the last γ = 24 months (p.106–107).
- Otherwise leave it.
- Step: w·(1 ± μ), with μ drawn from U[0, δ], δ = 0.019 (p.107).

**Firms: hiring and firing (eqs 6–7).**
- Upper band i̅ = φ̄·d_old and lower band i_ = φ_·d_old, with φ_ = 0.25 and φ̄ = 1. d_old is the demand for goods in the most recent month (p.107).
- Inventory below the lower band: a vacancy opens at once.
- Inventory above the upper band: one randomly chosen worker is fired, with a one-month lag (p.107).
- At most one hire or fire per month per firm (fn 18, p.107).

**Firms: price (eqs 8–10, Fig 3).**
- A price change is considered only when inventory is outside the bands (p.107).
- Bounds relative to marginal cost: upper 1.15·mc, lower 1.025·mc.
- Inventory below the lower band and p below the upper bound: raise.
- Inventory above the upper band and p above the lower bound: cut.
- Step: p·(1 ± ν), ν from U[0, ϑ], ϑ = 0.02. A new draw each time.
- The new price is adopted with probability θ = 0.75, "similar to Calvo" (p.107).
- Fig 3 labels the cut branch "p > upper bound". That is a typo. See A4.

**Households: search for sellers (p.107).** Households are processed in random order.
- Price search: with probability ψ_Price = 0.25, pick one random connected firm and one random unconnected firm. The unconnected firm is drawn with probability proportional to its employees. If its price is at least ξ = 1% lower, drop the old link and take the new one.
- Quantity search: a household that was demand-constrained last month picks one of the constraining firms, with probability proportional to the size of the shortfall. With probability ψ_Quant = 0.25 it drops that link and connects to a new firm. The paper does not say how the new firm is chosen (N13).

**Households: search for work (p.107).**
- Unemployed: visit a random firm. If it has a vacancy and pays more than the household's current wage, take it. Repeat until β = 5 firms have been visited.
- Employed and satisfied (w_f ≥ ω_h): with probability π = 0.1 visit one random firm. Accept if the offered wage exceeds the current wage.
- Employed and unsatisfied (w_f < ω_h): do the same with probability 1.

**Households: consumption plan (eqs 11–12, p.108).**
- P_h is the mean price of the household's 7 sellers.
- Planned real monthly consumption: c = min((m/P)^α, m/P), α = 0.9.
- The cap keeps planning inside the budget when m/P ≤ 1. Interest on savings is zero (p.108).

### 2.3 A day (pp.108–109)

- Households are served in random order.
- Daily demand is c/21. The household visits a random connected firm.
- If the household cannot afford it, demand falls to m/p. If the firm's stock is short, the firm sells all it has. Inventory never goes negative.
- The household tries another firm for the rest. It stops after n = 7 firms or when at least 95% of planned demand is met. Remaining demand vanishes (pp.108–109).
- After all households, each firm produces λ·l_f goods, with λ = 3, and adds them to inventory (eqs 13–14, p.109).

### 2.4 End of a month (p.109)

1. Firms pay every worker w_f. Households' money rises by the same amount.
2. A firm keeps a buffer of χ·w_f·l_f, χ = 0.1 (eq 15).
3. The rest of the firm's money is paid out as profit. All profit goes into one pool, shared among households in proportion to their current money (fn 22).
4. If a firm made a loss, it pays no profit and runs the buffer down. If even a zero buffer cannot cover wages, the workers accept an immediate wage cut that keeps the firm going. The paper says this is rare (fn 24).
5. Households update ω_h. If labour income exceeds ω_h, raise ω_h to that income. If income is lower, leave it (fn 25). A household unemployed during the month cuts ω_h by 10%.

### 2.5 Parameters (Table 1, p.110)

| Symbol | Value | Meaning | Page |
|---|---|---|---|
| H, F | 1,000 and 100 | households and firms | 110 |
| φ (households) | 0.25 | unused in any rule (A5) | 110 |
| ξ | 0.01 | price gap that triggers a switch of seller | 107, 110 |
| β | 5 | firms an unemployed household visits per month | 107, 110 |
| π | 0.1 | monthly job-search probability of a satisfied employee | 107, 110 |
| α | 0.9 | consumption exponent | 108, 110 |
| n | 7 | most firms a household asks per day | 109, 110 |
| ψ_Price | 0.25 | price-search probability | 107, 110 |
| ψ_Quant | 0.25 | quantity-search probability | 107, 110 |
| γ | 24 | months of full staffing before a wage cut | 107, 110 |
| δ | 0.019 | upper limit of the wage step μ | 107, 110 |
| φ̄ | 1 | upper inventory band, times d_old | 107, 110 |
| φ_ | 0.25 | lower inventory band, times d_old | 107, 110 |
| φ̿ (double bar) | 1.15 | upper price bound, times mc | 107, 110 |
| φ̲ (double underline) | 1.025 | lower price bound, times mc | 107, 110 |
| ϑ | 0.02 | upper limit of the price step ν | 107, 110 |
| θ | 0.75 | probability that a price change is adopted | 107, 110 |
| λ | 3 | goods per worker per day | 109, 110 |
| χ | 0.1 | buffer, as a share of the wage bill | 109, 110 |
| days per month | 21 | | 105 |
| ω cut | 10% | per month of unemployment (no symbol) | 109 |
| Burn-in, run | 1,000 and 6,000 months | 500 years of output | 110 |

Seven links per household are fixed by the text (p.105), not a Table 1 entry.

### 2.6 Table 2 in words (p.110)

Table 2 restates five rules and cites the sources of each.
1. Consumption: c = (m/P)^α. The cap of eq 12 is not repeated there.
2. Labour supply is 1.
3. Production is linear in labour.
4. A wage step is a uniform random relative change.
5. A price step is the same kind of change. The random variables are μ and ν.

## 3. Published results to dock against

| Result | Value in the paper | Page |
|---|---|---|
| Unsatisfied demand, share of planned demand | below 0.03% in 95% of periods | 111, Fig 4 |
| Employment in a 50-year window | between 957 and 1,000 (unemployment 0–4.3%) | 111, fn 28 |
| Cycles with no shock | endogenous, recurring dips below full employment, no peaks above it (Fig 4 shows a 50-year window) | 111, Fig 4 |
| Mean unemployed (baseline, θ > 0.25) | about 8 households | 117 |
| Mean unsatisfied demand (same) | about 0.0002 | 117 |
| Phillips curve | negative scatter of ΔP against unemployment, no slope given | 112, Fig 5 |
| Beveridge curve | negative scatter of vacancies against unemployment, no slope | 112, Fig 5 |
| Firm size (in demand) | right-skewed, skewness about 1.88, no fat tail | 112, Fig 6 |
| Share of firms changing price per month | median 9%, skewness about 0.47 | 112, Fig 6 |
| Output against lagged prices | below zero for negative lags, positive from lag 2; too strong below lag −3 | 112, Fig 7 |
| Money circulation | households' money falls over the month, firms' rises; flows reverse at month end | 113, Fig 7 |
| Long-run neutrality | 50 runs, money × U[1,2]; price change on the 45° line, output change flat, after 50 years | 113, Fig 8 |
| Short run, recession | 5% money shock, 2,500 pairs: peak +2.5% at 3 years, positive for 4 years | 114, Fig 9 |
| Short run, boom | no significant effect for 3 years; peak +1.4% at 4 years | 114, Fig 9 |
| Neutrality not rejected from | 6½ years (recession) and 14 years (boom) | 114 |
| Largest swing of the impulse response | about 4.5% | 114 |
| Butterfly effect | a 5% cut in one household's demand on one day changes the cycle's phase after about 100 years | 114–115, Figs 10–11 |
| Population size | the effect builds faster in a smaller economy; equal after 180 years | 116, Fig 12 |
| Reservation-wage cut κ | 2,500 repetitions per point; unemployment falls up to κ ≈ 20%, then flat; above 10% unsatisfied demand rises; at κ = 0 unemployment above 50% | 116–117, Fig 13 |
| Price flexibility θ | stable for θ > 0.25; below it the economy breaks down | 117, Fig 14 |
| Links per household k | quasi-equilibrium for 5 or more; breaks down below 5 | 117, Fig 14 |

## 4. Ambiguities and how we fill them

"S" means a sensitivity run is part of the protocol (section 7.9).

| # | Gap | Interpretation | Sens. |
|---|---|---|---|
| A1 | Marginal cost is undefined. | mc = w / (21·λ): wage per unit of monthly output (pp.105, 109). | |
| A2 | d_old: "demand" of the last month (p.107). | Units requested of the firm last month, including requests it could not meet (after the household's affordability cap). | S1: sales only |
| A3 | Acceptance rule: p.107 says wage "higher than the currently received wage"; also says unsatisfied employees seek w ≥ ω_h; fn 25 says an accepted wage is always above ω_h. | Unemployed accept if w ≥ ω_h. Unsatisfied employed accept if w ≥ ω_h. Satisfied employed accept if w is strictly above their current wage. | |
| A4 | Fig 3 labels the cut branch p > upper bound. | Follow the text (p.107): cut while p > lower bound. | |
| A5 | Household φ = 0.25 has no rule. | Unused. Recorded, not implemented. | |
| A6 | Initial conditions are not given (p.109). | Pinned in section 6.1 (IC-1). Post-burn-in statistics must agree under IC-2. | S2: IC-2 |
| A7 | Price index, units, timing of unemployment and vacancies. Fig 5's ΔP axis prints ×10³; the minus sign is lost (C9), so it is ×10⁻³ and ΔP runs from about −0.004 to +0.006 per month. The scale can be docked. Fig 10's price-index axis is read the same way, so its "12" is 0.012. | Price index = unweighted mean of posted prices at month end. ΔP_t = relative change from month t−1. Unemployment U_t^end at month end. Vacancies V_t = open positions after the month's hiring decisions, before household search; paired with U_t^start (unemployed at that moment). P2 and P3 test rank correlations. The 1st–99th percentile range of ΔP_t is reported against −0.004 to +0.006 (section 7.10). | S3: sales-weighted index; ΔP over 3 and 12 months; V and U both at month end |
| A8 | Emergency wage cut: "sufficient to keep the firm operating", only rarely (p.109, fn 24). | When money after the buffer is gone is below the wage bill, pay ⌊m_f / l_f⌋ per worker (possibly 0) and set the posted w_f to the larger of that and 1 nano. The cut is lasting because the paper gives no restoration rule. The ticket proposed "this month only". Report cuts of 5% or more and of 10% or more against fn 24 (0.01 and 0.006), both per cut and per firm-month, since the denominator is unknown. | S4: this month only (vacancy_wage and employment compose in either order) |
| A9 | Profit shares: "current liquidity" (p.109). | Households' money after all wages are paid. | |
| A10 | Order within a month. | §2.2 → 21 × §2.3 → §2.4, as the text. Households served in keyed random order (p.108). Within §2.2: firms first, then households do price search, quantity search, labour search, then plan consumption. On a month's first tick: fire-cut (`inventory_pricing_refresh`, phase information) → `vacancy_wage` → `snapshot` (copies firm `price`) → hire decision (`inventory_pricing`) → `snapshot` (copies firm `vacancies` V_t and worker `employer` U_t^start) → `job_search` → `employment` (all planning, in manifest order); `job_search`'s `staff` assigns the starting workers in phase demographics on the run's first tick, before targets are set. A worker hired on the first tick is paid the whole month. | |
| A11 | (m/P)^α is not neutral to the goods unit: the consumption share is (m/P)^(α−1). | Keep the paper's unit: one good, λ = 3 per worker-day. Integer subunits (milli-goods) are for representation only. | |
| A12 | Money creation by "helicopter drop" (p.113). | Multiply every balance (households and firms) by 1 + x through an authorised money-creation mechanism, never a direct write. The record of issued money gives the exact realised x. | |
| N1 | Vacancies: positions and quits. Fig 3 speaks of an "employment target". | Each firm has a target employment L*. A hire decision raises L* by 1. A fire decision lowers it by 1, a month later. A vacancy is L* − l_f when positive. Unfilled vacancies carry over. A quit by a worker leaves a vacancy. At most one new decision per month (fn 18). | S5: at most one open vacancy per firm |
| N2 | Wage rule memory. The text says "last month"; Fig 3 says "previous months". γ-window: reset or sliding. | Raise: a vacancy was open at the end of last month. Lower: no vacancy was open at the end of each of the last γ months. The window slides: the wage can fall every month while it holds. Raise takes precedence. | S6: counter resets after each cut |
| N3 | Firing: whom, when, pay. | A random worker is marked at start of month t and still works and is paid in month t. The link is cut at the start of month t+1, before that month's decisions. | |
| N4 | Visits: with or without replacement. | Without replacement, for the 7 daily firm visits and the β job visits. With k = n = 7 a household asks each seller once. | S7: with replacement |
| N5 | A firm with zero employees has weight 0 in the size-proportional draw (p.107) and may never be chosen. | Literal weight = employees. Report the count of firm-months with 0 employees. | S8: weight = employees + 1 |
| N6 | "Changes its price" (P5). | A firm changed its price in a month if its price at month end differs from its price at month start. | |
| N7 | Unsatisfied demand. | Planned minus bought, summed over households for the month, divided by planned. Includes stock-outs and affordability. | |
| N8 | Which months are "recession" and "boom" (Fig 9, p.114). | Section 7.7: lowest and highest decile of employment in the history. | |
| N9 | When the money shock hits in Fig 8, and what it is compared with. | The first day of the month after burn-in. Each shocked run is compared with the unshocked run on the same seed. | |
| N10 | Fig 14 varies k; does n move with it? | n stays at 7. A household asks min(k, n) sellers. | S9 at k = 10: n = k |
| N11 | Initial seed and generator. | The paper's RNG is not reproducible. Docking is on distributions, never on paths. | |
| N12 | Fig 5's vacancy axis shows 20–85 open positions with 100 firms. This is consistent with one new vacancy per firm and does not need carry-over. | No action. N1 stays as written; S5 tests it. | |
| N13 | Quantity search (p.107) does not say how the replacement firm is chosen. | Draw ∝ employees, as in price search, from firms the household is not linked to. | S10: uniform draw |
| N14 | "Demand-constrained" in quantity search (p.107) is not defined. | At least one seller supplied less than the household requested of it, after the affordability cap; shortfall = requested − supplied. Unmet only for lack of money does not count. With S7 (`replacement`), repeat visits add up, so a seller's shortfall can exceed the gap. | |

## 5. Mapping to EconLab

Existing modules are in `crates/mechanisms/src/`. Ticket goals were read for 38–43 only.

| Lengnick rule | EconLab | Parameter or note |
|---|---|---|
| 21-day month, daily and monthly cadences | Kernel `Calendar` with periods (`simulation.rs`). `issued_money` has an `every` parameter. | Month = 21 ticks. Not established: see no-ticket item 13. |
| 1,000 households, 100 firms | Manifest entity groups, as in `village.rs` | H, F |
| Fixed money stock | `fixed_money` (exists) | none |
| Helicopter drop, proportional to holdings (A12) | `issued_money` creates equal shares or destroys in proportion. It does not create in proportion. | **No ticket**: proportional creation |
| Production λ per worker-day | `recipe` (exists): labour into goods in whole batches | λ = 3 goods = 3,000 milli-goods |
| Wage and price adjustment by sell-out | `adjusting_prices` (exists, own design). Not the Lengnick rule. | Not used for docking |
| d_old (last month's demand) | Ticket 38, adaptive expectations, with speed 100% | Needs a monthly observation, not daily. Check. |
| Inventory bands, hire and fire | Ticket 39 | φ_, φ̄ as band parameters |
| Price rule: bounds over unit cost, random step, asymmetric | Ticket 39 | φ̲, φ̿, ϑ |
| Probability θ of adopting a price change | Ticket 39 removes the coin flip on purpose ("emerges from the band"). Lengnick has both. | **No ticket**: optional adoption probability. P8 needs it. |
| Vacancy-driven wage rule (raise on unfilled, lower after γ months full) | Ticket 39 covers prices and hiring only | **No ticket**, unless 39 is widened |
| Firing with a one-month lag | none | **No ticket** |
| Seven type A links, price search, switching threshold ξ | Ticket 40 delivers: option on `adjusting_prices` (`link`, `known`, `switch_ppm`) | k = 7, ξ. 40 samples k sellers; Lengnick rewires one link per month, with the new one drawn ∝ employees and gated by ψ_Price. Ticket 40 draws uniformly, not ∝ employees; variant left to 63/64. Check fit. Search runs daily with certainty (≈84× Lengnick's monthly ψ_Price = 0.25): P8c needs a frequency/ψ gate before docking. Switching is strict (p_new < p_old·(1 − ξ)); the paper's "at least ξ lower" would switch at the boundary (100 → 99 at ξ = 1%). |
| Quantity search (drop the firm that fell short) | Ticket 64 delivers: `quantity_search_ppm`, `search_weight`, `uniform_replacement`, `fallbacks`; price search as `price_search_ppm`, `switch_percent` (≤ rule) | Both run every tick on the previous tick's record. Monthly cadence and the month's summed shortfall: ticket 78. |
| Daily purchase: visit connected firms in turn, n = 7, stop at 95% | `market.rs` groups by price and rations. Ticket 40 gives service order. | **No ticket**: sequential visits with the 95% stop |
| Unemployed job search: β visits, accept w ≥ ω | Ticket 40 delivers: module `job_search` takes the best wage among m sampled vacancies. | Ticket 65 delivers `accept = first` (β visits, wasted when no vacancy; `replacement` for S7) |
| Employed search (π, and 1 if w < ω) | none | **No ticket** |
| Reservation-wage updates (−10% after an unemployed month; up to income) | Ticket 40 says ω "adapts" without a rule | **No ticket** |
| Consumption plan c = min((m/P)^α, m/P) | Ticket 41 (Lengnick's rule is one parameterisation) | α = 0.9. Needs the fixed-point power function (section 8). Ticket 41 is waiting for a user decision. |
| Monthly wage payment, χ buffer, profit pro rata to money | none | **No ticket**. The primitive `share::split` exists. |
| Emergency wage cut | none | **No ticket** |
| Series for P1–P5 (unemployment, vacancies, price index, sizes, shares changing price) | Ticket 42 defines other metrics. Experiment runner (ticket 32) exists. | Add the series in 43 |
| Fixed-point power function | none | **No ticket** |
| Reseeding from a snapshot (P7) | needs engine check | **No ticket** if not supported |

### Rules with no ticket (for the Master to draft)

1. Profit pro rata to money, with the χ buffer and monthly wage payment.
2. Emergency wage cut.
3. Reservation-wage updates (cut after an unemployed month, raise to income).
4. Firing with a one-month lag, and the employment target with carry-over vacancies (N1).
5. Vacancy-driven wage rule, unless ticket 39 takes it.
6. Probability θ of adopting a price change (ticket 39 removes it).
7. Quantity search (drop the firm that fell short).
8. Daily sequential purchase with n firms and the 95% stop.
9. Employed on-the-job search (π, and 1 when unsatisfied). Ticket 65 delivers `on_the_job_ppm`.
10. Proportional money creation for the helicopter drop.
11. Fixed-point power function and the shared integer helpers of section 8.
12. Reseeding a continuation from a snapshot (P7), if the kernel cannot do it.
13. Prerequisite for ticket 39: a test showing modules can trigger monthly inside a daily calendar (cadence is not established).

## 6. Design of the runs

### 6.1 Fixed settings (paper size)

- H = 1,000, F = 100, 21 days a month, burn-in 1,000 months, measured run 6,000 months (p.110).
- Sweeps (P8) and sensitivity runs use 1,000 months of burn-in and 1,000 measured months. Reason: they compare means, not tails, and the same seed is reused across grid points. The paper used 2,500 repetitions per point (fn 41), which we do not copy. We use 50 per point; the checks are thresholds, not curve fits.
- Units: money in nanos (1 money unit = 10⁹), goods in milli-goods (1 good = 1,000). Prices are nanos per milli-good. Section 8 gives the reasons.

**IC-1 (primary start).**
- Every household: money 100 units, ω = 60, employed.
- Every firm: wage 60 units, price 1.0 unit per good, inventory 360 goods, d_old = 600 goods, money 60 units (the buffer), 10 workers.
- Workers are assigned by a keyed shuffle. Each household gets 7 distinct random sellers.
- Check: mc = 60/63 = 0.952, so p/mc = 1.05, inside the bounds.

**IC-2 (check against dependence on the start).**
- 10% of households unemployed, ω drawn ×[0.8, 1.2] of 60.
- Wages ×[0.8, 1.2] of 60, prices ×[0.9, 1.1] of the firm's own wage-implied price.
- Household money uniform on [50, 150] units.
- Everything drawn from the stream `init`.

### 6.2 Seeds

A run's seed is `hash_text("lengnick-2013/<label>/<i>")` for i = 0, 1, … (decimal), using the kernel's SipHash (ADR 0004). Seeds do not depend on N, so adding runs never changes old ones.

| Label | Used for |
|---|---|
| `main` | P1–P5 (100 runs, IC-1) |
| `ic2` | the IC-2 check (20 runs) |
| `p6` | P6 (50 runs; base and shocked share the seed) |
| `p7h` | P7 histories (20) |
| `p7c` | P7 continuations (125 per history, indices 0–124) |
| `p8` | P8 sweeps (50 runs; the same indices across grid points, which are common random numbers) |
| `sens-<name>` | sensitivity runs (20 each) |

### 6.3 Common statistics rules

- Floats only for derived statistics (ADR 0013). Percentiles by nearest rank.
- Skewness is the sample moment ratio g1 = m3 / m2^1.5. Correlations are Spearman, average ranks for ties.
- α = 0.01 for each inferential test, judged on its own. About 8 tests count (the sign rules of P2–P5 are implied by the 95 rule, so the real ones are P6 twice, P7, and P8a's five). The family-wise level is at most about 0.08. We accept that and pool nothing.
- Median-in-band check (used by P1): sort the 100 per-run values. The interval from the 42nd to the 59th value covers the true median with probability at least 91.1%, with 4.4% in each tail. It is a TOST at α = 0.05. The check passes if this interval lies inside the stated band.
- Sign-count rule (used by P2–P5): the pass threshold is at least 95 of 100 runs. An exact one-sided binomial test of "rate ≤ 0.5" at α = 0.01 needs only 63 of 100, so the 95 rule implies it. Report the exact (Clopper–Pearson) 95% interval of the rate.

## 7. Pre-registered statistics

All of P1–P5 come from the same 100 `main` runs of 1,000 + 6,000 months. P1–P5 measures all 6,000 post-burn-in months.

### 7.1 P1: near equilibrium (p.111, p.117)

| | |
|---|---|
| Statistics, per run | (a) mean unemployed households U over months; (b) maximum U; (c) 95th percentile of monthly relative unsatisfied demand (N7). Also reported: minimum employment, cycle length (defined in amendment 2026-12-29, second). |
| Test | Median-in-band check on the 100 run values, α = 0.05 (TOST). |
| Bands | (a) 4 to 16 households (paper: about 8, p.117). (b) 30 to 90 (paper: about 43 in 50 years, 0–4.3%, p.111; a longer run reaches further). (c) at most 0.001 (paper: 0.0003; about 3 times). |
| Seeds, burn-in, length | 100 `main`; 1,000; 6,000 months |
| Pass | All three bands pass. Band (a) is a factor of 2 around the paper, (b) 0.70× to 2.1× and (c) about 3.3, because initial values, the price index and N1–N7 are ours. |
| Initial-condition check | 20 `ic2` runs against the first 20 `main` runs: Mann–Whitney two-sided, α = 0.01, on (a), (b), (c). Pass if none rejects. |

### 7.2 P2: Phillips curve (p.112, Fig 5)

| | |
|---|---|
| Statistic, per run | Spearman ρ between ΔP_t (relative change of the mean posted price) and U_t^end, over the 6,000 months |
| Test | Sign-count rule |
| Seeds, burn-in, length | 100 `main`; 1,000; 6,000 months |
| Pass | ρ < 0 in at least 95 of 100 runs |

### 7.3 P3: Beveridge curve (p.112, Fig 5)

| | |
|---|---|
| Statistic, per run | Spearman ρ between V_t (A7, N1) and U_t^start |
| Test, seeds, length | as P2 |
| Pass | ρ < 0 in at least 95 of 100 runs |

### 7.4 P4: firm-size skewness (p.112, Fig 6)

| | |
|---|---|
| Statistic, per run | Skewness g1 of firms' monthly demand in goods (C5), pooled over 100 firms and 6,000 months. Report the median over runs against 1.88. |
| Test, seeds, length | Sign-count rule; 100 `main`; 6,000 months |
| Pass | g1 > 0 in at least 95 of 100 runs. The 1.88 comparison is reported, not graded. |

### 7.5 P5: price-change frequency (p.112, Fig 6)

| | |
|---|---|
| Statistic, per run | Monthly share s_t of firms whose price changed (N6). Skewness of s_t, and its median. Report the median against 9%. |
| Test, seeds, length | Sign-count rule; 100 `main`; 6,000 months |
| Pass | Skewness of s_t > 0 in at least 95 of 100 runs. The median is reported, not graded. |

### 7.6 P6: long-run neutrality (p.113, Fig 8)

| | |
|---|---|
| Design | 50 runs from `p6`. Run i: burn in 1,000 months, then run two copies from the same state. The shocked copy multiplies all balances by 1 + x_i on the first day of month 1,001. x_i is drawn from U[0,1] in steps of 10⁻⁶ from the stream `helicopter`. The base copy has no shock. Both run 600 months more (50 years). |
| Statistics | For run i: ΔP_i, the relative difference of the mean price index over the last 60 months of the shocked and base copies; ΔY_i, the same for output (employment × 63 goods a month); Δm_i, the exact realised relative money change from the issue record. |
| Test | Ordinary least squares of ΔP_i on Δm_i, and of ΔY_i on Δm_i. 99% confidence interval for each slope (t, 48 degrees of freedom, α = 0.01). |
| Pass | The price-slope interval contains 1 and lies inside [0.9, 1.1]. The output-slope interval contains 0 and lies inside [−0.1, 0.1]. A wider interval fails (inconclusive counts as fail). |
| Cost | 50 × 2 × 1,600 months (amendment 2026-12-29; was 50 × (1,000 + 2 × 600)) |

### 7.7 P7: asymmetry (p.114, Fig 9)

| | |
|---|---|
| Design | The method of p.114. 20 histories from `p7h`. For each, burn in 1,000 months and record 600 months of employment E_t. Recession state: the first month after month 60 with E_t at or below the 10th percentile of E (nearest rank). Boom state: the first month after month 60 with E_t at or above the 90th percentile. For each of the two states, run 125 continuations with seeds `p7c/0` to `p7c/124`: from that state on, the keyed randomness uses the continuation seed. Each continuation is run twice with that seed, once with a 5% helicopter drop on the first day of the next month and once without. Run 60 months. |
| Statistic | For continuation j: D_j = mean over months 1–36 of (output shocked − output base), divided by the mean base output. Per history and regime: the mean of its 125 D_j. |
| Test | One-sided paired t-test across the 20 histories: mean D (recession) minus mean D (boom) is greater than 0. α = 0.01. Critical value t(0.99; 19) = 2.539. |
| Pass | The test rejects. Also reported: peaks and timing against 2.5% at year 3 and 1.4% at year 4, and the count of histories with a positive difference. |
| Cost | 2 regimes × 2,500 continuations × 2 copies × 60 months, plus histories |

Per regime the paper had 2,500 continuations (p.114). We split them over 20 histories so the answer does not rest on one starting state. The test unit is the history, because continuations within a history share the state.

### 7.8 P8: robustness directions (pp.116–118, Figs 13–14)

All three sweeps: 50 runs per grid point from `p8`, burn-in 1,000, 1,000 measured months. The shared baseline (κ = 10%, θ = 0.75, k = 7) is run once. 17 distinct configurations.

Definition. A configuration **self-organises** if the median over its 50 runs of mean U is at most 25 households and the median of mean relative unsatisfied demand is at most 0.008. The unemployment limit is the top of the axis in Figs 13–14. The unsatisfied-demand limit is the top of the axes of Fig 13 and of the θ panel of Fig 14. The k panel's axis tops at 0.5, so for P8c the same 0.008 is our choice, far below the 0.1–0.5 the plot shows for k < 5. It fails otherwise.

| Part | Design | Test | Pass |
|---|---|---|---|
| P8a: reservation-wage cut | κ ∈ {0, 5, 10, 15, 20, 30, 50}%, cut after the unemployed month (the dashed line) | Welch t, one-sided, α = 0.01, on mean U. Violations: κ_{i+1} against κ_i for adjacent κ in 0–20% (4 tests). Decline: κ = 0 against κ = 20%. | No violation rejects, and the decline rejects. The 30% and 50% points are reported only. |
| P8b: price flexibility | θ ∈ {0.10, 0.20, 0.30, 0.50, 0.75, 1.00}. The exact value 0.25 is not tested (C7). | The self-organisation definition above | θ ≤ 0.20 fails; θ ≥ 0.30 self-organises |
| P8c: links per household | k ∈ {3, 4, 5, 6, 7, 10}, n = 7 (N10) | The self-organisation definition | k ≤ 4 fails; k ≥ 5 self-organises |

A "non-increasing" claim cannot be proved by tests. P8a rejects only increases that are large enough to see, and requires a clear overall decline.

### 7.9 Sensitivity runs

Each uses 20 runs (`sens-<name>/0` to `/19`), burn-in 1,000, 1,000 measured months. For each, recompute P1(a–c), P2, P3 on the 20 runs and report them next to the same statistics computed on the first 1,000 post-burn-in months of `main/0` to `main/19`, not the full 6,000-month runs. Nothing is graded. The result is a verdict of "same pass/fail on P1–P3" or "differs", with the numbers.

| Run | Change |
|---|---|
| S1 (A2) | d_old = sales only |
| S2 (A6) | IC-2 |
| S3 (A7) | sales-weighted price index; ΔP over 3 and 12 months; V and U both at month end |
| S4 (A8) | emergency cut for this month only (employment `cut` = `period`: the cut applies to that period's pay and the wage is left unchanged, so vacancy_wage and employment compose in either order) |
| S5 (N1) | at most one open vacancy per firm |
| S6 (N2) | wage-cut counter resets after each cut |
| S7 (N4) | visits with replacement |
| S8 (N5) | size-proportional weight = employees + 1 |
| S9 (N10) | k = 10 with n = 10 (reported against the k = 10 point of P8c) |
| S10 (N13) | replacement firm in quantity search drawn uniformly |

Also report the count and size of emergency wage cuts per run against fn 24 (A8).

### 7.10 Reported only

- ΔP_t: its 1st and 99th percentiles over all months and `main` runs, against about −0.004 and +0.006 (Fig 5, p.112).
- Fig 7 (p.113): the correlation of output with price index at lags of −8 to +8 quarters, from the monthly series of the 100 `main` runs. Definitions: amendment 2026-12-29, second.
- Butterfly effect (pp.114–116, Figs 10–12): a 5% cut in one household's demand on one day. Report the mean absolute output difference after 120 years against the benchmark, as in fn 37. Not graded. Carried by ticket 102 (amendment 2026-12-29, second).
- Money circulation (p.113): households' and firms' money over a month. Not graded. Run `circ`: amendment 2026-12-29, second.

### 7.11 Compute budget

About 3.7 million simulated months in total. P1–P5: 700k. IC-2: 140k. P6: 160k (amendment 2026-12-29). P7: 640k. P8: 1.7M. Sensitivity: 400k (10 runs × 20 seeds × 2,000 months, counting S2).

## 8. Fixed-point plan

No `f64` in state transitions. Everything below uses `i64` with `i128` for products, checked arithmetic, and the kernel's keyed draws. The only kernel draws used are `between(min, max)` and `next_u64`. `fraction()` returns a float and is not used.

### 8.1 Scales

| Quantity | Scale | Why |
|---|---|---|
| Money | nanos: 1 unit = 10⁹ | Total money is about 1.1×10⁵ units, or 10¹⁴ nanos. A drop of ×2 stays below 10¹⁵. Limit is 9.2×10¹⁸. |
| Goods | milli-goods: 1 good = 1,000 | Production λ = 3,000 milli-goods per worker-day |
| Price | nanos per milli-good | p = 1.0 per good is 10⁶. Resolution 10⁻⁶ relative. |
| Wage | nanos per month | w = 60 units is 6×10¹⁰ |
| Payment | price × quantity, exact | No rounding on any payment |
| Random fractions | ppm: integers 0 to 10⁶ | μ, ν |
| Probabilities | exact ratios of small integers | ψ = 1/4, θ = 3/4, π = 1/10, drawn as `between(0, den−1) < num` |

### 8.2 The power function x^0.9

Needed once per household per month: c = z^0.9 in goods when z = m/P ≥ 1 good. When z < 1 good, z^0.9 is above z, so the cap picks z. No power is needed.

1. **z.** z_q32 = ⌊(m << 32) / (1000·P)⌋ as i128. This is z in goods with 32 fraction bits. P is the mean seller price in nanos per milli-good.
2. **log2.** Let e be the position of the top bit of z_q32. Put the mantissa x in [1, 2) with 62 fraction bits by a shift. Repeat 40 times: square x and shift right by 62. If x ≥ 2, halve it and write a 1 bit, else a 0 bit. The 40 bits are the fraction. L = ((e − 32) << 40) + fraction, with 40 fraction bits. L ≥ 0 because z ≥ 1.
3. **Scale.** y = ⌊9·L / 10⌋. Integer part n = y >> 40, fraction f = y & (2⁴⁰ − 1).
4. **exp2.** Start with r = 2⁶². For k = 1 to 40: if bit k from the top of f is set, r = (r · T_k) >> 62. Here T_k = 2^(2^−k) with 62 fraction bits. The constants come from integers only: T_0 = 2⁶³ and T_k = isqrt(T_{k−1} << 62). They are written into the source as a `const` table. A test regenerates them with the same integer square root chain.
5. **Result.** c_q16 (milli-goods, 16 fraction bits) = ((r << n) · 1000 · 2¹⁶) >> 62. The largest intermediate is about 2¹⁰⁵.
6. **Cap.** c = min(c_q16, z in milli-goods with 16 fraction bits). Compare after step 5, in the same units.

**Error bound.** The relative error of z^0.9, before the final rounding to 2⁻¹⁶ milli-goods, is below 2⁻³⁶ (about 1.5×10⁻¹¹). The sources are: 40 bits of log (2⁻⁴⁰), the division by 10 (2⁻⁴⁰), 40 multiplications (about 40·2⁻⁶²) and the table (2·2⁻⁶²). The domain is z up to 2²⁰ goods. Outside it the function returns an error, not a wrong value.

**Oracle for the test.** The test may use `f64::powf` as an independent check, because a test is not state. The comparison is made on r (the Q.62 value before the final rounding to Q.16) and must agree within 2⁻³⁴ relative over a grid from 1 to 2²⁰ goods. `powf` takes z_q32 / 2³² as its input (exact in f64), not the exact m/P: rounding z to z_q32 alone costs up to 0.9·2⁻³². Compared after the final rounding, the tolerance is 10⁻⁹ relative plus 1 Q.16 unit. No exact c^10 = z^9 check is used: it needs about 370-bit integers.

### 8.3 Daily demand c/21

c_q16 is split over the 21 days by cumulative rounding with one keyed phase draw u from `between(0, 21·2¹⁶ − 1)`, per household per month. Day d buys ⌊(c_q16·(d+1) + u) / (21·2¹⁶)⌋ − ⌊(c_q16·d + u) / (21·2¹⁶)⌋ milli-goods. The 21 amounts add up to ⌊c_q16/2¹⁶ + u/(21·2¹⁶)⌋. That rounds c to a whole milli-good with an unbiased random rule, and no day is favoured. The existing `share::split` already has this form (equal wants, one draw below the total), so it is reused.

### 8.4 Multiplicative steps μ and ν

- Draw k from `between(0, 19000)` for μ and `between(0, 20000)` for ν. This is U[0, δ] and U[0, ϑ] on a 10⁻⁶ grid. The mean is exactly half the limit.
- Step magnitude = ⌊w·k / 10⁶⌋ (and the same for p). Apply the sign. Rounding the magnitude down in both directions keeps rises and cuts symmetric. The bias is below 1 nano per step.
- The sign is the rule's direction, not a draw.

### 8.5 Proportional shares

- **Profit pool** (pro rata to money): `share::split(wants = m_h, available = pool, u)`. Each household gets its exact share rounded up or down, with probability equal to the remainder. The shares sum to the pool. The remainder is spread by the keyed draw, never to the lowest index. If total money is 0, nothing is paid and profit stays in the firms.
- **Emergency wage:** w_f = ⌊m_f / l_f⌋. The remainder (fewer than l_f nanos) stays in the firm. The floor of 1 nano applies only to the posted wage, never to the amount paid.
- **Money creation** (A12): each balance gets ⌊m·x_ppm / 10⁶⌋ new nanos. The truncated remainders are not created. The realised Δm is the sum from the issue record, so no bias enters the statistic.

### 8.6 Proportional selection

Selection by employees (price search) or by shortfall (quantity search) uses exact integer weights. Draw u from `between(0, W − 1)`, W the sum of weights. Walk the cumulative sum in firm-id order and take the first firm where it exceeds u. No rounding exists, so no remainder exists. If W = 0, fall back to a uniform draw among the eligible firms. Count these events (N5). N13's draw uses the same method.

### 8.7 Threshold comparisons (all exact, by cross-multiplication)

| Rule | Integer test |
|---|---|
| Switch seller (ξ = 1%) | 100·p_new ≤ 99·p_old |
| Lower inventory band (0.25) | 4·i < d_old |
| Upper inventory band (1) | i > d_old |
| Price upper bound (1.15·mc = 23/20 · w/63,000) | Raise only if 20·63,000·p < 23·w |
| Price lower bound (1.025·mc = 41/40 · w/63,000) | Cut only if 40·63,000·p > 41·w |
| 95% of demand met | 100·bought ≥ 95·wanted |
| Buffer (χ = 0.1) | buffer = ⌊w_f·l_f / 10⌋ |
| Reservation-wage cut κ | ω_new = ⌊ω·(100 − κ) / 100⌋. κ = 10 is the paper's. The bias is below 1 nano. |
| Reservation raise | ω = income, exact |
| Mean price P_h | Sum of k prices divided by k, rounded to nearest, ties to even (k is 7, but varies in P8c and S9) |
| Affordability | q = ⌊m / p⌋ milli-goods; payment = p·q exact |
| Marginal cost | mc per milli-good = w / (21·3·1000) = w / 63,000, never divided; always cross-multiplied as above |

### 8.8 What stays float

Only reported summaries: means, skewness, Spearman ρ, OLS slopes, t statistics (ADR 0013). They never go back into a run.

### 8.9 Order and ties

- Orders ("random order" of households and firms) come from sorting by each entity's own keyed draw, ties broken by entity id (ADR 0004). The order is independent of container iteration.
- Never iterate an unordered map in a state transition (ADR 0002).

## 9. Resolved by the economist (2026-12-20)

1. A8: the lasting wage cut stays. The reason is that the paper gives no restoration rule. S4 is its sensitivity run. Frequencies are reported per cut and per firm-month.
2. P1: band (a) is tightened to 4–16 households. (b) and (c) stay.
3. P8 thresholds are accepted.
4. Cadence is not established. Prerequisite before ticket 39: a test must show modules triggering monthly inside a daily calendar. Add it to the "no ticket" list as item 13.
5. The Δ-P scale can be docked (A7), the oracle and tolerance of 8.2 were corrected, and quantity search has a stated rule (N13).

Still open, for the user and ticket 43: whether to ask the author for the Java source.

## Amendments

**2026-12-20 (Master, after economist triage of tickets 54–65).**
- N14: "demand-constrained" in quantity search (p.107) means at least one seller supplied less than the household requested of it, after the affordability cap. Shortfall = requested − supplied at that seller. A plan left unmet only for lack of money does not count, because the paper ties the rule to being restricted by a firm.
- The section 5 rules with no ticket now have tickets 54–65 (`.scratch/docking-gaps/`). Ticket 56 (lasting employment) covers a gap section 5 missed: labour was a daily spot market. Ticket 64 also covers the price-search fit marked "Check fit".

**2026-12-27 (Master, after the economist's review of ticket 43; approved by the user).**
- §6.1 starts: IC-1's worker shuffle and seller draw, and IC-2's values and network, are each one fixed keyed draw made by the generator (`tools/docking/lengnick/generate.ts`, keys `lengnick-2013/ic1/init`, `lengnick-2013/ic2/init`, `lengnick-2013/ic2/network`), not draws from the kernel stream `init` per seed. Every `main` seed shares one IC-1 start and every `ic2` seed one IC-2 start. The IC-2 check (§7.1) therefore compares two fixed starts; it samples one point of the IC-2 distribution. Reason: a manifest cannot draw a firm's price from its own drawn wage.
- §6.1 IC-2: "the firm's own wage-implied price" is 1.05 × w / 63 per good, IC-1's markup over unit cost.
- §5 d_old (A2): the month's asks are summed over all 21 days, each day's after its market (`adaptive_expectations` `add_phase` = settlement), and the expectation updates at the next month's first tick. Month 1's decisions use IC-1's d_old of 600 goods.

**2026-12-28 (Master, after ticket 87's pilot and the economist's verdict; decided by the user).**
- A8 and S4 swap. The primary rule is now the emergency cut **for this month only**: a firm that cannot pay its whole bill pays each worker ⌊m_f / l_f⌋ (possibly 0) that month, and its posted wage is left unchanged (employment `cut` = `period`). The lasting cut becomes sensitivity run S4 (employment `cut` = `lasting`). This supersedes A8's rule column and §9 item 1. fn 24's count and size of cuts are still reported, per cut and per firm-month.
- Reason, from the paper's text: fn 24 says cuts are rare and only "sufficient to keep the firm operating". Under the lasting rule a cut can take the wage to 1 nano, below 53 nanos §8.4's raise step rounds to 0, and the firm can never raise its wage again: an absorbing state the paper does not describe. Ticket 87's pilot (`docs/docking/lengnick-2013/pilot.md`) found it in the engine and in the reference (ticket 80) alike: 62–78% of firm-months idle and mean V 5,000–6,300 against Fig 5's 20–85. No main result existed when this was decided.
- Before ticket 88, the pilot is rerun under the new rule (ticket 91). If V stays above 1,000, the next suspect is N1's unlimited carry-over of vacancies (N12, S5); any further change is again by dated amendment.

**2026-12-28, second (Master, after ticket 91's pilot rerun and the economist's recommendation; decided by the user).** Written before any run with S5.
- Ticket 91's rerun does not settle (`docs/docking/lengnick-2013/pilot.md`, second run). The wage trap is gone, but U_end and V swing in boom-bust cycles. In the engine V peaks at about 1,070, about 10.7 open vacancies per firm. The reference shows the same pattern (mean V 512–523 in both windows).
- Candidate rule: S5, at most one open vacancy per firm (N1, N12). The reason comes from the paper's text, not from our numbers. fn 18 allows one hiring decision a month. Fig 5 shows 20–85 open positions with 100 firms, which is possible only if vacancies do not pile up.
- Test: ticket 92 reruns the pilot (`experiments/pilot.json`'s seeds, IC-1, 600 months) with S5 and nothing else changed, the cut staying `period`. The reference gets the same option and is rerun beside it (IC-1, seed 1, 600 months). The thresholds are ticket 87's, unchanged, judged on the engine's mean of the three seeds in both windows (150–300 and 450–600):
  - The **settle tests**: mean U_end 4–16; mean V ≤ 170; median price changers ≤ 0.18; idle firm-months ≤ 5%; `wage.min` ≥ 53 nanos throughout; the idle share does not rise between the windows.
  - The reference's run (IC-1, seed 1) is judged by the same six tests.
- Nothing else changes: the base manifests, the `main/0` fingerprints and every other label stay as they are.
- Outcome, fixed now:
  - **All six hold:** S5 becomes the primary rule and N1's unlimited carry-over becomes sensitivity run S5. A ticket then swaps them as ticket 91 did, updating the fingerprints, and 88 follows.
  - **Any test fails** (between settling and collapse counts as failing): the rules change no further. A8 (`period`) and N1 as written are final. 88 onward proceed under them, and the main result reports that the paper is not reproduced under its stated rules, with the sensitivity runs (S4, S5 and the others) showing which rules drive the gap.
  - **The engine and the reference disagree on settle or fail,** that is, the two overall verdicts differ (all six hold for one, any test fails for the other). That is a docking discrepancy, not a rule question. Stop, and the user decides.
- Reported either way, not graded: the emergency-cut rate per firm-month against fn 24's 0.01 (ticket 91: 17–36% in the engine, 11–17% in the reference).
- One change at a time: S5 is not paired with any other change.

**2026-12-28, third: note, not a rule change (Master, after the economist's review of third-party code).**
- §4 names no absorbing idle state, but N5 and N13 together allow one. A firm with no workers sells nothing, so quantity search drops it from its customers' links. Its d_old falls to 0, so both inventory bands are 0 and it never posts a vacancy. With weight = employees it is never drawn as a new seller. It stays idle for good.
- The pilot's third run fits this account. Idle firm-months rise between the windows, from 16.6% to 34.0%. With no vacancy, N2 cuts an idle firm's wage every month, by δ/2 = 0.95% on average: 0.9905^300 ≈ 1/17.5 over 300 months, against the 17.3-fold fall in `wage.min` the pilot measured. Idle firms with stock keep cutting price as marginal cost falls, which accounts for most of the excess price changers.
- No rule changes: A8 (`period`) and N1 stay final under the second 2026-12-28 amendment. S8 (weight = employees + 1) is the pre-registered test of this trap and is reported beside S10. Exploratory runs that are not pre-registered are in ticket 93.
- The paper says the original Java is available on request (fn 10, p.104), and the sim4edu port (Nardin and Wagner, 2018) describes it as about 2,100 lines. A rule change can only come from the paper's text or the author's code or word.

**2026-12-29 (Master, ticket 84, on the economist's route of 2026-12-27 and 2026-12-29; approved by the user).**
- §6.1 and §6.2, the helicopter start: P6 and P7's histories run on `ic1-helicopter.json`, IC-1 with `fixed_money` replaced by `issued_money` (issuer: one `authority` entity appended last, holders households and firms, amount 0, so it issues nothing until a drop) and nothing else changed. Under the same seed its series equal IC-1's bit for bit (tested over 12 months of `main/0`). The authority's `issued` starts at the money IC-1 holds, 106,000 units, so total money equals `issued` − `destroyed` at every tick. `p7h` therefore starts from `ic1-helicopter.json`, not `ic1.json`.
- §7.6 design: both copies of run i start at tick 0 under the shared seed `p6/i` and run 1,600 months. They reach the same state at tick 21,000 deterministically, so no saved state is needed. The shocked copy's drop is `issued_money` `scale_ppm` = x_i, `once` = tick 21,001, the first day of month 1,001, in the policy phase before that month's decisions; each balance gains ⌊balance × x_i / 10⁶⌋.
- §7.6 x_i: x_i = `hash_text("lengnick-2013/p6/<i>/helicopter")` mod 1,000,001 parts per million, a fixed key per run made by the generator, not a draw from the kernel stream `helicopter`. It is still uniform on {0, 10⁻⁶, …, 1} up to a modulo bias below 10⁻¹².
- §7.6 Δm_i = (issued at tick 21,021 − issued at tick 21,000) / issued at tick 21,000, from the `issued` series; slightly below x_i because of rounding (at most 1,100 nanos in 1.06·10¹⁴).
- §7.6 Cost: 50 × 2 × 1,600 = 160k months, replacing 50 × (1,000 + 2 × 600) = 110k. §7.11: P6 160k; the total stays about 3.7 million.

**2026-12-29, second (Master, ticket 99, on the economist's triage of ticket 81 and drafts; approved by the user).** Written before any `main` run and before any comparison with ticket 80.

*Two verdicts.* §7.1–§7.8's bands, sign rules and tests stay as written: they are the verdict against the paper. The test below is a second, separate verdict: docking with ticket 80's clean-room reference. Both are reported.

*Distributional test against ticket 80.*
- Samples: the 100 `main` runs against 100 reference runs (`simulate({start: "ic1", seed: 1…100, burnIn: 1000, months: 6000})`, primary rules). Both use 1,000 + 6,000 months, and both are reduced by the same `stats.ts` code. The two samples are independent, not paired.
- Statistics, one value per run: P1(a) mean U_end; P1(b) max U_end; P1(c) 95th percentile of monthly relative unsatisfied demand; P2 ρ; P3 ρ; P4 g1 of firm demand; P5 median s_t.
- For each: a two-sided Mann–Whitney test (normal approximation, tie-corrected) at α = 0.01; Vargha–Delaney A with a 99% CI A ± 2.576·σ̂, σ̂ from the Brunner–Munzel rank variance estimate (unpooled), clipped to [0, 1]; and the Hodges–Lehmann shift with a 99% CI by Moses's method (normal-approximated rank limits), also given relative to the reference median.
- No multiplicity correction: a rejection counts against docking, and a correction would make passing easier. The chance of a false fail is at most 1 − 0.99⁷ ≈ 6.8%.
- A statistic is **consistent** if the test does not reject **and** A's 99% CI lies inside [0.29, 0.71] (no large effect). Non-rejection alone is not equivalence.
- The engine docks with the reference if all seven are consistent. Otherwise the report says "differs on X" and gives the numbers. A difference leads to investigation, never to tuning.
- Power: with 100 runs a side the test has 80% power at d ≈ 0.50 (Mann–Whitney's efficiency 0.955 against the t test), and A's 99% CI half-width is about 0.105.
- Reported, not graded: P5 skewness, mean V, idle firm-months, the emergency-cut rate, both price indices, N5 fallbacks.

*§7.1 cycle length (reported only).* From each run's monthly U_end over the 6,000 measured months: subtract the run's mean, then take the periodogram at the frequencies j / 6,000 for j = 5…500 (periods of 12 to 1,200 months). The cycle length is 6,000 / j at the largest power; on a tie, the smaller j. Report the median and the 10th and 90th percentiles (nearest rank) over the 100 `main` runs, beside the same from the 100 reference runs. Not graded.

*§7.10 Fig 7 (reported only).*
- Output each month is 63 goods × (1,000 − U_end), as in P6 and the reference; the engine has no output metric.
- The price index is the unweighted month-end mean of firm prices (A7). The sales-weighted index (sales_money / sales_goods) is reported beside it, as for P2.
- Quarters: measured months 1–3 make quarter 1, and so on, giving 2,000 quarters. Output is summed over the three months; the price index is the mean of the three month-end values.
- Detrending (our choice; the paper's method could not be checked): logs, then an HP filter with λ = 1,600 for each run on its own. A second version, also fixed now, uses log first differences.
- Lag: r(k) = Pearson corr(y_t, p_{t+k}) over the 2,000 − |k| overlapping quarters (1,999 − |k| for the differenced version), k = −8…+8. Positive k means the price comes after output. This is the one exception to §6.3's Spearman rule: Fig 7 is a standard Pearson cross-correlogram.
- Pooling: r(k) for each run, then the median and the 5th and 95th percentiles over the 100 runs for each k.

*§7.10 money circulation (reported only).*
- One run, label `circ`, seed `circ/0`, start `ic1.json`, primary rules, 1,000 + 120 months (23,520 days) with `every: 1`. Metrics: `money_households` and `money_firms` only (ticket 88; `total` with `over: end`).
- The runner has no burn-in field, so rows start at day 1 and the first 1,000 months are discarded in the analysis.
- Size: 1,120 months × 0.077 s ≈ 86 s plus the cost of a row a day: minutes. It may run before the build is finished.
- Reported: the mean share of money held by households on each day of the month (1–21) over the last 120 months; the last 3 months plotted; the share of months in which households' money on day 20 is below day 1; and a check that households plus firms equal 106,000 units on every day.

*§7.10 butterfly effect.* Carried by ticket 102 (user, 2026-12-29). Its shock, experiment and statistic (fn 37: mean absolute output difference after 120 years) are fixed by a later dated amendment before any butterfly run. Until then it is neither run nor dropped. Fig 12 (population size, p.116) is not run: the design has no population sweep and the paper's claim is qualitative.

*Deviation log*, reported in the results:
- IC-2 start stock and d_old: 360 / 600 goods in the engine, 324 / 540 in the reference (README against ticket 80's interpretation 4). It fades in the burn-in.
- Starts: the engine uses one fixed IC-1 or IC-2 draw for every seed (amendment 2026-12-27); the reference draws per seed.
- The reference's own random generator, and its job search, where an employed household's one visit can land on its own firm (ticket 80, interpretation 14): different draws, the same rules.
- P8 uses 50 runs a point against the paper's 2,500.
- P7 is 20 histories × 125 continuations.
- P6 runs from tick 0 on the helicopter start (amendment 2026-12-29).
- The A8/S4 swap (amendment 2026-12-28) and the S5 outcome: the paper is not reproduced under its stated rules.
- The emergency-cut rate is 19–23% of firm-months against fn 24's 1%.
- P8c's 0.008 limit is our choice.
- The unweighted price index is pulled down by idle firms, so P2 is reported beside S3.
- The reference computes x^0.9 in f64; the engine uses §8.2's fixed point.
- Output is derived from U_end (Fig 7 above).

*Run schedule.* One process at a time, in this order:
1. `circ` (allowed now, minutes).
2. `main/0`, then its fingerprint check.
3. The rest of `main`.
4. The 100 reference runs.
5. `ic2`.
6. `p6`.
7. `p7h`, then `p7c` (each p7c tick needs that history's E_t).
8. `p8`.
9. `sens` S1–S10.
10. The butterfly run (ticket 102).

Steps 2–10 are the full design, about 3.5 days. The user scheduled them for after the EconLab build is finished (2026-12-29, ticket 101); until then only runs under two hours are made. If the machine is needed meanwhile, pause with `kill -STOP` and resume with `kill -CONT`.

**2026-12-29, third (Master, ticket 100, on the economist's review; approved by the user).** Written before any sensitivity run.

*Verdict for 20 runs.* §7.9 promises a "same pass/fail on P1–P3" verdict. But §6.3's median-in-band check and the 95-of-100 sign rule are defined for 100 runs, and the sensitivity runs have 20. The rule for 20 runs, fixed now:
- P1 (a), (b), (c) pass if the nearest-rank median of the 20 run values lies in the §7.1 band ((a) 4 to 16, (b) 30 to 90, (c) at most 0.001).
- P2 and P3 pass if ρ < 0 in at least 19 of the 20 runs.
- The same rule is applied to `main/0` to `/19` over their first 1,000 post-burn-in months.
- The verdict is "same" when all five outcomes match main's, and "differs" otherwise. The report gives the numbers behind it.

*S3 (A7).* Reduced with its own definitions:
- P2 on the sales-weighted index (one-month ΔP), and on the unweighted index with ΔP over 3 and 12 months.
- P3 with V and U both at month end (`vacancies_end`).
- These are reported beside the verdict above.

*Emergency cuts (fn 24).* Each sensitivity run also reports the count and size of emergency wage cuts per firm-month, as main does.
