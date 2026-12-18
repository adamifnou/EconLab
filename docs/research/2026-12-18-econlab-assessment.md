# EconLab at the end of Phase 2: an assessment of an accounting-exact, economy-agnostic kernel for agent-based economics

*Written by the `economist` reviewer agent on 2026-12-18, from the repository at `develop` 1c6d2a8 (after ticket 25). No web access: references come from memory and are marked † where the year or venue is uncertain.*

## Abstract

EconLab is a framework for agent-based economic simulation. It separates a kernel that knows nothing about economics from replaceable economic modules, and a declarative Model Manifest puts them together. Its distinctive commitments are:

- exact whole-number accounting with a conservation check every tick;
- money as a guarded invariant rather than a built-in;
- random numbers keyed by purpose rather than drawn from a sequence;
- a manifest in which every unused category of mechanism must be declared absent.

We place EconLab beside general ABM toolkits, macro agent-based models, stock-flow consistent (SFC) modelling and the reproducibility literature. Its infrastructure is sound and in places unusual. But its economic content is still minimal: zero-intelligence households, a market in which every buyer sees every price, no expectations, one good, no credit and no empirical validation. Today EconLab is a credible testbed for comparing allocation mechanisms, for teaching and for methodological work on reproducibility. It is not yet a tool for macroeconomic research or policy. We rank the steps that would change that.

## 1 Introduction

Agent-based computational economics (ACE) models economies as interacting, heterogeneous agents and treats aggregates as outcomes rather than assumptions (Tesfatsion 2006; Epstein & Axtell 1996). It has long faced four recurring criticisms:

- Assumptions are buried in code.
- Results are hard to reproduce (Edmonds & Hales 2003; Wilensky & Rand 2007).
- Accounting can leak, so money or goods appear from nowhere. The SFC tradition exists partly to stop this (Godley & Lavoie 2007; Caiani et al. 2016).
- Validation is weak (Fagiolo, Moneta & Windrum 2007).

EconLab (`ECONLAB_SRS.md`) is built mainly against the first three. Its stated principle is "The kernel guarantees consistency. The model defines the economy" (SRS 1.1). This paper asks what has actually been built, how it compares with existing work, and who can usefully use it now. The evidence is the repository itself: code, architecture decision records (ADRs), tickets and the benchmark report.

## 2 What EconLab is

**Layers.** The kernel (`crates/kernel/src`, about 2,700 lines including error types) knows entity types with typed properties, resources, atomic transactions, events, a calendar with phases, and random numbers (`crates/kernel/src/lib.rs`). It has no notion of money, ownership, market or firm. A CI script fails the build if the kernel depends on any other workspace package (`scripts/check-kernel-deps.js`, SRS 3.2).

The economics lives in `crates/mechanisms`, which has eleven modules:

- behaviour: `subsistence`, `random_need`;
- production: `recipe`, `materials_recipe`;
- allocation: `administrative_allocation`, `posted_prices`, `adjusting_prices`;
- money: `fixed_money`, `issued_money`;
- `population` and `business` (`crates/mechanisms/src/lib.rs:35-45`).

Modules never call each other. They communicate only through properties and stocks in the shared world, a blackboard design (`docs/adr/0005-modules-meet-in-the-world.md`). So replacing a module means editing the manifest, and a checkpoint is just the world, the tick and the seed.

**Manifest.** A manifest (`crates/model`) lists the engine and module versions, the module parameters, the entity schemas, the starting groups, the calendar, the phases and the seed. Each of nine mechanism categories must be either used or explicitly declared absent (`crates/model/src/manifest.rs:187`; SRS 15.1). For example, `examples/first-village.json` declares Information, Demographics, Finance, Ownership, Institutions and ExternalSector absent. Manifests are JSON files that round-trip exactly (`docs/adr/0007-json-through-serde.md`). A browser editor built with Svelte, running the engine as WebAssembly, can open, check, edit, run and chart them (ADRs 0008 and 0009; tickets 20–22).

**Exactness.** Amounts that must balance are `i64` with checked arithmetic, and overflow is an error (`docs/adr/0003-whole-number-amounts.md`). Each resource keeps running inflow and outflow totals. At the close of every tick the kernel checks that closing stock equals opening stock plus inflows minus outflows (`crates/kernel/src/resource.rs`; `close_tick` at `crates/kernel/src/simulation.rs:264`).

Money is deliberately not a resource. It is a whole-number property, and `fixed_money` registers an invariant, checked before every commit, that the total never changes (`docs/adr/0006-money-is-a-guarded-property.md`). Under `issued_money`, only one institution creates or destroys money, and it keeps running `issued` and `destroyed` totals (`crates/mechanisms/src/issued_money.rs`). Transactions are all-or-nothing, and each change records its before and after values.

**Reproducibility.** Each random number is SipHash-2-4 of the seed, process, stream, tick, entity and draw count (`docs/adr/0004-random-numbers-from-siphash.md`; `crates/kernel/src/random.rs`). An extra draw in one place therefore does not shift luck elsewhere, and runs with the same seed stay comparable after they diverge. Bit-identical repeat runs are promised in only two pinned environments: native on Apple Silicon, and WebAssembly in a pinned Chromium (`docs/adr/0002-reproducibility-environments.md`).

**Heterogeneity.** Since ticket 25 (ADR 0011), a starting group can draw each member's value uniformly from a `Between` range. Module parameters marked per agent can read each agent's own property. `examples/varied-village.json` uses both.

**Evidence of quality.** About 350 Rust `#[test]` functions run, plus Playwright browser specs, all through one `npm run check` in CI. The benchmark (`docs/benchmarks/phase-2.md`, Apple M2) reports:

- median tick about 2.0 ms at 1,000 people, 21 ms at 10,000 and 115 ms at 50,000 (30 ticks only);
- 50 years at 10,000 people in 463 s, with memory bounded.

## 3 Related work and state of the art

**General ABM toolkits.**

- NetLogo (Wilensky 1999) dominates teaching and has a browser version, NetLogo Web.
- Repast (North, Collier & Vos 2006) offers Java/Simphony and HPC variants. The exact HPC citation is uncertain.
- MASON (Luke et al. 2005) is a fast, single-process Java core with separate visualisation.
- Mesa (Masad & Kazil 2015) is the Python standard.
- Agents.jl (Datseris, Vahdati & DuBois 2022) emphasises performance with little code.

All of these are general-purpose. None checks economic conservation or money invariants at the framework level. Agents and their accounting are user code. Railsback, Lytinen & Jackson (2006) review platforms of that generation. abcEconomics/ABCE (Taghawi-Nejad) is a Python economics framework that, as recalled, treats goods as physical and conserved. It may be the closest in spirit, but its exact guarantees and publication details are uncertain.

**Macro agent-based models.**

- The Keynes+Schumpeter family (Dosi, Fagiolo & Roventini 2010) reproduces business cycles, firm-size distributions and growth from boundedly rational firms.
- EURACE (Deissenberg, van der Hoog & Dawid 2008) and Eurace@Unibi are large, multi-market models, originally built on the FLAME framework.
- CATS (Delli Gatti et al. 2011, *Macroeconomics from the Bottom-up*) stresses financial fragility and heterogeneous interacting agents.
- JAMEL (Seppecher, around 2012, in *Macroeconomic Dynamics*; year uncertain) is a Java model with endogenous money.
- Mark-0 (Gualdi, Tarzia, Zamponi & Bouchaud 2015) is a deliberately minimal model that shows tipping points.
- Lengnick (2013) gives a small baseline model.
- Dawid & Delli Gatti (2018) survey the field.
- Poledna et al. (around 2023, *European Economic Review*; details uncertain) forecast with a full-population model of Austria.

These are models, not frameworks. Each fixes its own institutions, and their economic content far exceeds EconLab's.

**Stock-flow consistency.** Godley & Lavoie (2007) require every flow to come from somewhere and go somewhere, with sectoral balance sheets kept consistent. Caiani et al. (2016) carry this into agent-based models as a benchmark. In this literature consistency belongs to a particular model, is usually checked in floating point up to a tolerance, and covers full balance sheets, including debt.

**Zero intelligence and market microstructure.** Gode & Sunder (1993) showed that budget-constrained random traders in a double auction achieve high allocative efficiency, so market institutions can do much of the work attributed to rationality. ABIDES (Byrd, Hybinette & Balch, around 2019–2020) simulates exchange microstructure with message-level realism.

**Reproducibility and description.**

- The ODD protocol (Grimm et al. 2006, updated 2010 and in *JASSS* 2020) standardises model description, and ODD+D (Müller et al. 2013) adds decisions.
- Docking (Axtell, Axelrod, Epstein & Cohen 1996) and replication studies (Edmonds & Hales 2003; Wilensky & Rand 2007) show how often published ABMs cannot be reproduced.
- Counter-based and hash-based random number generators (Salmon et al. 2011; Claessen & Pałka 2013) are the technical precedent for EconLab's keyed random numbers.
- Calibration and validation methods are reviewed by Fagiolo, Moneta & Windrum (2007) and Platt (2020), and by Lamperti, Roventini & Sani (2018) for surrogates.

## 4 Assessment

### 4.1 Strengths

1. **Integrity is enforced, not hoped for.** Goods are checked every tick and money at every commit, in exact integers, independent of any model. A module cannot leak bread or money without the run failing, which a test or a reviewer would notice. This turns a class of silent ABM bugs into loud failures.
2. **Assumptions are machine-readable.** Requiring each category to be "used or declared absent" makes the manifest a partial, checkable ODD. A reader of `growth-village.json` sees that Information and ExternalSector are absent by declaration, not by omission.
3. **Neutrality is real at the kernel level.** The same kernel runs the village with and without money, and with administrative or price allocation (Phase 1 exit criterion, AC-13). A dependency check enforces the separation.
4. **Reproducibility is designed in.** Keyed draws make processes stateless, checkpoints tiny and paired-seed comparisons meaningful. The promise is honestly scoped to two environments, as SRS 17.1 requires.
5. **Disciplined engineering.** Tests are written first, there is one full check, ADRs record the alternatives rejected, and benchmarks are reported as measurements, not capacities (`docs/benchmarks/phase-2.md`, last line).

### 4.2 Novelty: what is distinctive, and what is only sound engineering

Three things appear distinctive (this is not an exhaustive survey):

- **Conservation and monetary invariants as framework services, with the kernel also running with no money at all.** This is not tied to one model, as in SFC-ABMs, and not left to users, as in Mesa or NetLogo.
- **Mandatory declaration of absent mechanisms.**
- **The combination:** a neutral kernel, exact integers, keyed reproducibility and zero-install browser execution in one system.

These are sound but not new:

- hash or counter-based random numbers (Salmon et al. 2011);
- transactions with event records (event sourcing);
- blackboard-style module coupling;
- WebAssembly in the browser (NetLogo Web already runs in browsers);
- stateless processes and small checkpoints.

The contribution is infrastructure. EconLab makes no new economic claim, and it does not yet make one possible that other tools cannot.

### 4.3 Weaknesses and threats to validity

- **Zero-intelligence agents.** Households have fixed hours and a fixed (or randomly varied) need for one good, and make no saving decision (`crates/mechanisms/src/subsistence.rs`; the spec's W4 weakness). Gode & Sunder show that zero-intelligence results can come from the institution rather than the agents. In EconLab the institution is itself stylised (next point), so results risk being artefacts of both.
- **Every buyer sees every price.** `market.rs:68` sorts all sellers by price. Buyers fill from the cheapest group, with chance rationing. This is not Walrasian tâtonnement, since no equilibrium is computed, but buyers know everything and nobody searches. Price dispersion, one of the spec's target patterns, can hardly emerge.
- **Prices move by a fixed step every day.** A seller that sold out raises its price by p%, and any other seller cuts it, every day (`market.rs:147-152`). There is no inertia, so the "prices change in occasional steps" pattern is excluded by construction.
- **Rounding of price steps.** The step is ⌊price·p/100⌋ with a minimum of 1. At price 150 and p = 5 the step is 7 (4.7%). At price 10 it is 1 (10%). At price 1 the price can only rise. Whole-number exactness thus creates discreteness effects near price floors. The benchmark notes that wages and prices drift to their floor (`docs/benchmarks/phase-2.md`, scenario notes).
- **No expectations or memory.** All three examples declare Information absent (for example `examples/growth-village.json:321`). Agents do not forecast, so the core mechanisms of macro ABMs, such as expectations-driven investment and adaptive or heuristic-switching expectations (Brock & Hommes 1997), are missing.
- **The reference economies are not plausible macroeconomies.** By the benchmark's own notes, issued money "piles up in households". The population declines in the long run, about 0.58 children per newborn. Unmet need peaks near 80% early on in the 10,000-person run. These runs show that the machinery works, not that the economics is plausible.
- **"Exact" covers less than it suggests.** Goods and money are conserved, but there are no balance sheets, debt or sectoral accounts yet (ADR 0006 defers them to Phase 3). EconLab is conservation-exact, not yet SFC in the Godley–Lavoie sense.
- **Scale is moderate.** The largest full-mechanism measurement is 50,000 people for 30 ticks. The 300,000 tier is measured only for the bare kernel (ticket 18, scope notes). Properties are looked up by name on every access (ticket 02 note). Extrapolating linearly (an extrapolation, not a measurement), 300,000 people would need about 0.7 s per tick, or roughly 3.5 h for 50 years. Frameworks such as MASON and Agents.jl, or the large models of Axtell and Poledna et al., run far larger populations.
- **Weak coupling of random numbers after divergence.** By ADR 0004's own consequence, paired runs share luck only while their entity ids match. Once births or firm entries differ, the matching is lost.
- **A barrier for economists.** A new mechanism requires Rust (ADR 0001). Declarative rules (ticket 26) are not built yet. The user guide is partly stale: `docs/creating-worlds.md` still says worlds can't be saved to files, which ticket 19 made possible.
- **The neutrality of the taxonomy.** The kernel is neutral, but the nine categories and the standard phase names (planning, settlement, insolvency and so on) are a modelling lens. A gift economy or a commons has to fit into them.
- **No validation.** The tests verify that the code matches the specification. They do not validate the model against the world. The pattern measurements and the calibration of Phase 5 do not exist yet, and no published model has been replicated (docked).

## 5 Usefulness: for whom, and when

**Teaching (useful now, with conditions).** The same village can be run with and without money, or with rule-based sharing versus prices, in a browser with no install. Every unit of bread and money can be accounted for. That is a good teaching tool for the role of institutions, in the spirit of Gode & Sunder. The conditions: course material, and an instructor who presents the stylised market as stylised.

**Methodological research (useful now).** EconLab suits studies of reproducibility, common-random-number designs, accounting-error detection and manifest-based model description. Its guarantees are its subject matter.

**Substantive research (not yet).** Questions about cycles, inequality or firm dynamics need expectations, search, saving and credit. Each is planned (`.scratch/smarter-agents/spec.md`; SRS 22, Phase 3). Until then, other models such as Keynes+Schumpeter, CATS or Mark-0 are better. Comparative work on allocation mechanisms in small economies is the exception, and is feasible now.

**Policy (not yet).** This needs fiscal and credit institutions, calibration, and tests on years outside the fitting period (SRS 22, Phase 5). Exact accounting can lend runs an air of precision they lack. Exactness is not accuracy.

## 6 Roadmap recommendations, ranked

1. **Expectations, then limited information and search.** This removes the two largest validity threats (W2, W3). Each behaviour should come with a test showing its effect goes in the expected direction, as the spec already requires.
2. **Dock a published model.** Reproduce something like a Gode–Sunder zero-intelligence double auction or Lengnick (2013) inside EconLab, as a new module set, and compare the results. This is the strongest credibility test a framework can pass, and it exercises neutrality.
3. **Pattern measurements and a paired-seed sweep harness.** Bring this part of Phase 5 forward, so the target patterns can be observed and reported, including failures. The keyed random numbers already support common random numbers.
4. **Balance sheets with debt, checked as an SFC transaction-flow matrix.** This makes the consistency claim match the SFC literature (Phase 3).
5. **Several goods, and households choosing hours and saving.** These give agents real choices (W4).
6. **Generate an ODD+D-style description from the manifest.** It is cheap and makes the declared-absent design pay off for readers.
7. **Scale work.** Measure 300,000 people with every mechanism running, and stop looking up properties by name, before claiming larger populations.

## 7 Conclusion

EconLab has built what most ACE projects leave until later or never build:

- a neutral kernel that is enforced, not just intended;
- exact conservation of goods and money;
- reproducibility scoped honestly to tested environments;
- manifests that state their absences.

These are real merits and partly distinctive. The economics on top is still a demonstration: identical rules, a market with full price visibility, no foresight and one good. Its value now is as a rigorous testbed and a teaching tool. Whether it becomes a research instrument depends on Phase 3's behaviour work, and on letting patterns emerge and be reported honestly rather than tuned.

## References

Marked † where the year or venue is uncertain.

- Axtell, R., Axelrod, R., Epstein, J. M., Cohen, M. D. (1996). Aligning simulation models: a case study and results. *Computational and Mathematical Organization Theory*.
- Brock, W. A., Hommes, C. H. (1997). A rational route to randomness. *Econometrica*.
- Byrd, D., Hybinette, M., Balch, T. H. (2019/2020†). ABIDES: towards high-fidelity multi-agent market simulation. ACM SIGSIM PADS†.
- Caiani, A., Godin, A., Caverzasi, E., Gallegati, M., Kinsella, S., Stiglitz, J. E. (2016). Agent based-stock flow consistent macroeconomics: towards a benchmark model. *Journal of Economic Dynamics and Control*.
- Claessen, K., Pałka, M. (2013). Splittable pseudorandom number generators using cryptographic hashing. Haskell Symposium.
- Datseris, G., Vahdati, A. R., DuBois, T. C. (2022). Agents.jl: a performant and feature-full agent-based modeling software of minimal code complexity. *Simulation*.
- Dawid, H., Delli Gatti, D. (2018). Agent-based macroeconomics. *Handbook of Computational Economics*, Vol. 4.
- Deissenberg, C., van der Hoog, S., Dawid, H. (2008). EURACE: a massively parallel agent-based model of the European economy. *Applied Mathematics and Computation*.
- Delli Gatti, D., Desiderio, S., Gaffeo, E., Cirillo, P., Gallegati, M. (2011). *Macroeconomics from the Bottom-up*. Springer.
- Dosi, G., Fagiolo, G., Roventini, A. (2010). Schumpeter meeting Keynes: a policy-friendly model of endogenous growth and business cycles. *Journal of Economic Dynamics and Control*.
- Edmonds, B., Hales, D. (2003). Replication, replication and replication. *JASSS*.
- Epstein, J. M., Axtell, R. (1996). *Growing Artificial Societies*. MIT Press / Brookings.
- Fagiolo, G., Moneta, A., Windrum, P. (2007). A critical guide to empirical validation of agent-based models in economics. *Computational Economics*.
- Gode, D. K., Sunder, S. (1993). Allocative efficiency of markets with zero-intelligence traders. *Journal of Political Economy*.
- Godley, W., Lavoie, M. (2007). *Monetary Economics*. Palgrave Macmillan.
- Grimm, V., et al. (2006). A standard protocol for describing individual-based and agent-based models. *Ecological Modelling*. Updates 2010 (*Ecological Modelling*) and 2020 (*JASSS*†).
- Gualdi, S., Tarzia, M., Zamponi, F., Bouchaud, J.-P. (2015). Tipping points in macroeconomic agent-based models. *Journal of Economic Dynamics and Control*.
- Lamperti, F., Roventini, A., Sani, A. (2018). Agent-based model calibration using machine learning surrogates. *Journal of Economic Dynamics and Control*.
- Lengnick, M. (2013). Agent-based macroeconomics: a baseline model. *Journal of Economic Behavior & Organization*.
- Luke, S., Cioffi-Revilla, C., Panait, L., Sullivan, K., Balan, G. (2005). MASON: a multiagent simulation environment. *Simulation*.
- Masad, D., Kazil, J. (2015). Mesa: an agent-based modeling framework. Proceedings of SciPy.
- Müller, B., et al. (2013†). Describing human decisions in agent-based models: ODD+D. *Environmental Modelling & Software*.
- North, M. J., Collier, N. T., Vos, J. R. (2006). Experiences creating three implementations of the Repast agent modeling toolkit. *ACM TOMACS*.
- Platt, D. (2020). A comparison of economic agent-based model calibration methods. *Journal of Economic Dynamics and Control*.
- Poledna, S., Miess, M. G., Hommes, C., Rabitsch, K. (2023†). Economic forecasting with an agent-based model. *European Economic Review*†.
- Railsback, S. F., Lytinen, S. L., Jackson, S. K. (2006). Agent-based simulation platforms: review and development recommendations. *Simulation*.
- Rothschild, M., Stiglitz, J. E. (1970). Increasing risk: I. A definition. *Journal of Economic Theory*.
- Salmon, J. K., Moraes, M. A., Dror, R. O., Shaw, D. E. (2011). Parallel random numbers: as easy as 1, 2, 3. SC11.
- Seppecher, P. (around 2012†). Flexibility of wages and macroeconomic instability in an agent-based computational model with endogenous money. *Macroeconomic Dynamics*.
- Tesfatsion, L. (2006). Agent-based computational economics: a constructive approach to economic theory. *Handbook of Computational Economics*, Vol. 2.
- Wilensky, U. (1999). NetLogo. Center for Connected Learning and Computer-Based Modeling, Northwestern University.
- Wilensky, U., Rand, W. (2007). Making models match: replicating an agent-based model. *JASSS*.

---

## Appendix: the `random_need` floor

**Code.** `crates/mechanisms/src/random_need.rs:33-37` computes `today = (need + U{-v..v}).max(0)`.

**The choice changes nothing today.** In `examples/varied-village.json`, each person's need is at least 2 and `need_swing` has a maximum of 2, so the floor never binds. Options A and B would draw the identical range, so results are bit-identical. The choice only matters for future manifests where v > need.

**What "agnostic" asks of this module.** Every option needs some rule at 0, because consumption can't be negative, and every rule is an assumption. An agnostic module should:

- apply the declared number as written, or say plainly that it doesn't;
- make the consequences visible;
- never pick a rule for the aggregate it produces.

**Exact numbers** (computed with fractions):

| Case | A: clip | B: narrow to min(v, need) | C: relative |
|---|---|---|---|
| need 1, v 3 | mean 1.429, var 2.24, support 0..4 | mean 1.000, var 0.67, support 0..2 | p 100%: mean 1.000, var 0.50, support 0..2 |
| need 0, v 2 | mean 0.600, var 0.64 | mean 0, var 0 | mean 0, var 0 |
| need 3, v 2 | mean 3, var 2.00 | same as A | p 33%: mean 3, var 0.50 |

Sweeping v from 0 to 5 at need 1:

- A's mean goes 1.00, 1.00, 1.20, 1.43, 1.67, 1.91, and its variance 0, 0.67, 1.36, 2.24, 3.33, 4.63.
- B's variance stays at 0.67 for every v ≥ 1.

### Option A: keep it (swing always ±v, floor at 0)

- **Best case.** The declared v is applied exactly as written. The only deviation is the physical constraint every option must respect. No rule is added. Because max(0, ·) preserves order, the median of today's need is exactly `need`, so `need` keeps a clean meaning: the typical day. Per-agent heterogeneity drawn with `Between` survives in full. No version change is needed and shipped results are unchanged.
- **Costs.** Once v > need, v also raises the level of need, not just its spread. It stops being a mean-preserving spread in the Rothschild–Stiglitz sense, so a sweep over v mixes "more risk" with "more demand". For example, 1,000 households with need 1 and v 3 demand 1,429 bread a day on average instead of 1,000. That 43% shift could be misread as "uncertainty raises demand". A household with need 0 would also show phantom demand: 0.6 a day at v 2. The user guide says "never below 0" but does not mention the rise in the mean. The module's doc comment does.

### Option B: narrow the swing to min(v, need)

- **Best case.** `need` stays exactly the mean. Turning variation on never shifts expected demand, so any change in outcomes comes from the variation itself.
- **Costs.**
  - It silently rewrites a declared parameter. At need 1, v 3 the manifest promises a uniform draw from −3 to 3 (variance 4), but the run delivers variance 0.67.
  - Sweeps saturate: every v ≥ need gives the same result.
  - It erases heterogeneity drawn with `Between`. Need-1 households drawn v ∈ {0,1,2,3} all end up with effective v ∈ {0,1,1,1}.
  - A household with need 0 can never vary.
  - Volatility now depends silently on level. Since `population` sets need to the sum of household members' needs, a household's volatility changes with births, deaths and ageing, and the manifest says nothing about it.
  - It adds a behavioural rule chosen for a statistical property (keeping the mean), not for how people behave. That is closer to what "Emergence, not imposition" warns against.

### Option C (new): relative variation in percent, mean-preserving by construction

Declare `relative_variation` p as a whole number from 0 to 100:

1. Draw X uniformly from need·(100−p) to need·(100+p).
2. Draw R uniformly from 0 to 99.
3. Set today = ⌊(X + R)/100⌋.

The arithmetic is all whole numbers. The mean is exactly `need`, because random rounding is unbiased in expectation. The result can never go below 0 because p ≤ 100, so no floor rule is needed. Examples: need 1, p 100 gives mean 1.000, var 0.50, support 0..2; need 3, p 33 gives mean 3.000, var 0.50, support 2..4; need 18, p 67 gives mean 18.000, var 48.7.

- **Best case.** Every sweep over p is a clean mean-preserving spread for every household. Raising p means the same thing at every level of need and survives changes in need from `population`. There is no hidden floor and nothing is rewritten.
- **Costs.**
  - It assumes volatility proportional to need. A household of 6 swings 6 times as much as a single. Independent shocks per person would give about √6 times. That is another assumption, just a different one.
  - It needs a new parameter or a version-2 module, and two draws per household.
  - It cannot express "a swing bigger than the need" without bringing back a floor.
  - Need 0 never varies.

### Option D (new): make the floor policy an explicit manifest choice

Add a parameter `at_zero` with the values `"clip"` (A, the default) and `"narrow"` (B).

- **Best case.** The assumption moves into the manifest, as SRS 2.2 asks ("no important economic behaviour should be silently introduced"). Both research needs are served, and existing manifests are unchanged.
- **Costs.** It is a setting most users can't judge, and it doubles the test surface. It sets a precedent for policy flags in every module. And it fixes neither option's flaws; it only lets the user pick one.

*Aside, for later:* drawing the shock per person and summing per household would let a household's volatility follow from its composition, about √members, instead of being imposed. Today, though, `population` owns need and the module draws per household.

### Recommendation

1. Keep A as random_need version 1. It applies the declared number literally, its only distortion is a physical constraint, it keeps `need` as the median, and it changes no shipped result.
2. Make its consequence visible: state in `docs/creating-worlds.md` that the mean rises once variation > need (need 1, v 3 gives 1.43), and chart mean `need_today` next to mean `need`.
3. Reject B, because it silently rewrites a declared setting and erases drawn heterogeneity.
4. When Phase 5 sweeps need pure risk experiments, add C as a separately named, opt-in parameter rather than changing A.
