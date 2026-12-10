# Software Requirements Specification (SRS) — v3.0
## General-Purpose Reprogrammable Economics Simulation Framework (`EconLab`)

* **Document Version:** 3.0 (Micro-Kernel Architecture, Explicit Assumption Manifest, Balance-Sheet & Insolvency Mechanics, Decoupled Pipelines, Propose–Commit Fuzzy Engine, Reproducibility & Boundary Checkpointing)
* **Date:** December 9, 2026
* **Target Environment:** Web Browser Client (Web Worker + WebAssembly) + Lightweight Home Server (Persistence & Artifact Store)

---

## 1. Introduction

### 1.1 Purpose
This specification defines the requirements for **EconLab v3.0**, a general-purpose, modular framework for building and running computational economic simulations. Rather than hardcoding a single economic theory (such as capitalism, central planning, barter, or a fixed macroeconomic model), EconLab separates an **invariant economic micro-kernel** (entities, resources/assets, double-entry ledgers, multi-frequency scheduler, deterministic RNG, and transactional commit engine) from **pluggable economic mechanism modules** and **user-authored laws/institutions**.

### 1.2 Scope
EconLab v3.0 enables users to:
* Construct or modify economic regimes—from a minimal free-market baseline to a closed single-home economy with a State Housing Bank, rent-to-claim rules, rent rebates, and lifetime income-scaled loans, or alternative institutional arrangements—without rewriting core engine code.
* Inspect and configure every theoretical assumption explicitly through a versioned **Assumption Manifest**.
* Define **typed citizen/entity schemas**, **multi-stage life cycles**, **jobs/roles**, **production functions**, **pluggable market/allocation mechanisms**, and **composable institutions**.
* Author crisp and fuzzy/graded rules via a visual builder backed by a deterministic **`Evaluate -> Propose -> Commit`** rule engine with complete fuzzy algebra and bounded execution.
* Execute runs locally on modest client computers (Web Worker + WebAssembly) with **CPU/budget pacing**, while saving **configurations, Assumption Manifests, and boundary-safe checkpoints** to a **home server** for multi-day resumption and paired-seed scientific experimentation.

### 1.3 Definitions & Key Concepts
* **Economic Micro-Kernel:** The invariant core providing typed entity storage, resource/asset/claim registries, double-entry ledger accounting ($\text{Assets} = \text{Liabilities} + \text{Equity}$), multi-frequency scheduling, deterministic PRNG streams, and atomic state commits.
* **Assumption Manifest:** A mandatory, versioned configuration header declaring which behavioral, monetary, production, information, and allocation mechanisms govern a run.
* **Mechanism Module:** A swappable implementation bound to a kernel interface (e.g., Leontief production, Cobb-Douglas production, posted-price market, double auction, central rationing, priority-budget consumer decision).
* **Asset Separation:** Distinct representation of **physical asset**, **legal ownership**, **economic possession/use**, **financial claim/encumbrance**, and **valuation basis**.
* **Propose–Commit Rule Pass:** A deterministic two-phase execution model where rules read an immutable phase snapshot (`Evaluate`), emit structured mutation proposals (`Propose`), resolve conflicts, and apply validated atomic changes (`Commit`).
* **Boundary Checkpoint:** A cryptographically verified, atomic snapshot captured exclusively at a safe post-validation tick boundary.

---

## 2. Overall Architectural Philosophy

### 2.1 Framework vs. Single-Model Simulator
EconLab is designed as a **framework for executing explicit economic models**, not an assumption-free black box. Because no economic simulation is truly assumption-free, EconLab requires every scenario to declare its structural choices in an **Assumption Manifest** while ensuring the underlying micro-kernel remains neutral across market, planned, cooperative, barter, or mixed institutional designs.

### 2.2 Six-Layer Reference Architecture
1. **Authoring & Experimentation Layer (Browser UI):** Visual rule/institution/life-cycle/job builders, Assumption Manifest editor, spatial/zone inspectors, causal trace explorer, and paired-seed comparison dashboards.
2. **Economic Model Definition Layer (Declarative Schemas):** Assumption Manifest, typed entity/property schemas, production recipes/functions, institution specifications, and rule graphs.
3. **Simulation Orchestration Layer (Kernel Scheduler):** Multi-frequency calendar, ordered phase pipeline, deterministic entity iteration, event bus, and `Evaluate -> Propose -> Commit` coordinator.
4. **Domain & Financial Mechanism Layer (Pluggable Modules):**
   * *Real Economy Modules:* Production, consumption/decisions, labor, spatial zones/housing, external sector (open economy).
   * *Financial & Legal Modules:* Double-entry ledgers, monetary creation/settlement, credit/loans, insolvency/bankruptcy waterfalls, asset title & encumbrances.
5. **Validation, Diagnostics & Scientific Layer:** Three-tier validation (accounting, mechanism, economic plausibility), causal event tracing, paired-seed control, and sensitivity/ablation runners.
6. **Runtime & Persistence Layer:** Browser Web Worker + WebAssembly runtime, CPU budget pacing, boundary checkpoint serializer, and lightweight home-server REST API.

---

## 3. Specific Functional Requirements

### 3.1 Economic Micro-Kernel & Assumption Manifest
* **FR-1.1 (Invariant Micro-Kernel):** The core engine shall provide universal primitives—entities, typed property stores, physical/intangible resources, contracts/claims, double-entry ledgers, deterministic PRNG streams, and atomic phase commits—without hardcoding specific policy regimes or economic doctrines.
* **FR-1.2 (Mandatory Assumption Manifest & Transparency — FR-9):** Every simulation configuration shall include an inspectable, serialized **Assumption Manifest** explicitly declaring active models for:
  * Monetary creation, settlement, and policy authority;
  * Agent decision-making and information visibility;
  * Production functions and input-output rules;
  * Market matching, allocation, and price formation;
  * Insolvency and default resolution;
  * Open vs. closed economy border rules.
* **FR-1.3 (Editable Starter Templates):** The system shall provide starter manifests and rule sets (e.g., *Minimal Free-Market Baseline*, *Closed Single-Home Economy with State Housing Bank & 90% Rent Rebate*, *Open Trade Economy*) that populate visual editors as fully modifiable configurations.

### 3.2 Three-Axis Monetary System & Stock-Flow Consistency
* **FR-2.1 (Three-Axis Monetary Architecture):** Monetary mechanics shall be configured across three independent dimensions:
  1. **Money Creation Regime:** `fixed_conservation` (zero net creation), `commercial_deposit_creation` (loans create corresponding deposit liabilities subject to reserve/capital constraints), or `sovereign_mint_burn` (authorized institutional issuance/retirement).
  2. **Settlement Mechanism:** `bearer_cash`, `central_reserves`, or `bilateral_credit_clearing`.
  3. **Monetary & Prudential Policy:** Configurable reserve requirements, capital adequacy ratios, interest rate corridors, and interbank/central clearing rules.
* **FR-2.2 (Double-Entry Balance Sheets & Stock-Flow Consistency — FR-10):** Every economic and financial entity shall maintain a structured balance sheet satisfying $\text{Assets} = \text{Liabilities} + \text{Equity}$. Every financial transaction, loan issuance, interest accrual, fee retention, rebate, or write-off shall generate balanced debit/credit entries with zero unaccounted leaks.

### 3.3 Asset Lifecycle, Ownership & Valuation
* **FR-3.1 (Decoupled Asset Representation):** Physical and spatial assets (such as land parcels, housing units, equipment, and inventory) shall separately represent:
  * **Physical State:** Condition, capacity, depreciation/spoilage rate, location (`region_id`, `zone_id`).
  * **Legal Ownership:** Owner entity ID (or co-ownership shares).
  * **Economic Possession / Use:** Occupant, lessee, or operator entity ID.
  * **Financial Encumbrances:** Mortgages, liens, leases, or rent-to-claim escrow balances attached to the asset.
* **FR-3.2 (Multi-Basis Valuation):** Assets shall track distinct, labeled valuation bases: `book_value` (acquisition/construction cost net of depreciation), `last_trade_value` (most recent realized transaction price), and `assessed_value` (rule/formula valuation for taxes, collateral, and reporting).

### 3.4 Insolvency, Arrears & Debt Resolution Process
* **FR-4.1 (Distinction of Insolvency States):** The engine shall distinguish between:
  * **Liquidity Insolvency:** Insufficient liquid funds to meet immediate obligations;
  * **Balance-Sheet Insolvency:** Total liabilities exceed total assets under a configured valuation basis;
  * **Contractual Default:** Breach of a specific lease, loan, wage, or delivery obligation.
* **FR-4.2 (Configurable Payment Waterfall & Resolution Pipeline):** Agents and institutions shall process due obligations through an explicit priority waterfall (e.g., *essential subsistence $\rightarrow$ contractual rent/housing $\rightarrow$ debt service $\rightarrow$ taxes $\rightarrow$ discretionary purchases $\rightarrow$ savings*). Unpaid obligations shall execute a configurable state machine:
  1. `arrears_accrual` (recording unpaid debt + optional penalty interest);
  2. `grace_or_restructuring` (term extension or payment plan);
  3. `collateral_seizure_or_eviction` (lawful transfer of possession/title);
  4. `bankruptcy_liquidation_and_write_off` (asset liquidation and explicit write-off against creditor equity/reserves).

### 3.5 Typed Entities, Life Cycles, Jobs & Agent Decision Architecture
* **FR-5.1 (Schema-Registry Custom Properties):** Users shall define custom entity properties via a **Typed Schema Registry** (specifying field name, data type `bool | int | float | enum | entity_ref`, default value, units, and mutability) stored in compact typed arrays rather than unvalidated dynamic dictionaries.
* **FR-5.2 (Configurable Life Cycles & Jobs):** Users shall define demographic life cycles (aging rates, stages such as `youth`, `working_adult`, `retired`, transition triggers, inheritance/estate rules on death, and initial endowment rules on birth/entry) and job/role definitions (e.g., `mechanic`, `builder`, `clerk`, `merchant`, including eligibility, productivity modifiers, and compensation rules).
* **FR-5.3 (Pluggable Agent Decision Models & Bounded Information):** Users shall select per-agent-class decision modules—including `priority_budget_heuristic`, `utility_maximization` ($U_i(x_1,\dots,x_n)$), `threshold_rule_based`, `bounded_rationality`, or custom rule-driven behavior—and configure **Information Views** (e.g., local zone prices, sampled job/housing listings, moving-average expectations) so simulations do not silently assume global omniscience.

### 3.6 Production & Resource Transformation Primitive
* **FR-6.1 (First-Class Production Module):** Producers/firms shall transform inputs into outputs via a pluggable production model $Q = A \cdot f(K, L, M)$, supporting:
  * `leontief_recipe` (fixed input-output proportions of labor, capital capacity, and intermediate materials);
  * `cobb_douglas` and `linear` production functions;
  * `capacity_and_working_capital_constrained` production.
* **FR-6.2 (Input, Inventory & Depreciation Tracking):** Production steps shall consume raw/intermediate inventories, respect labor/capital availability, track capital wear/depreciation, and compute unit production costs for pricing and accounting.

### 3.7 Decoupled Market & Exchange Pipeline
* **FR-7.1 (Five-Stage Market Architecture):** Every exchange venue (goods, labor, housing/property, credit, or external trade) shall separate five pluggable stages:
  1. **Order / Listing Submission:** Bids, asks, rental/sale listings, and job postings;
  2. **Matching & Allocation Algorithm:** `seeded_random` (preventing ID-order bias), `pro_rata`, `price_time_priority`, `bilateral_search_score` (for heterogeneous housing/jobs), or `central_allocation`;
  3. **Price Formation Mechanism:** `posted_price`, `uniform_clearing_auction` (with explicit tie-breaking and non-intersection handling), `bilateral_negotiation`, or `administered_price`;
  4. **Atomic Settlement:** Indivisible commit updating ledger balances, physical possession, legal title, and contract records simultaneously;
  5. **Unfilled-Order Disposition:** `expire`, `carry_over`, or `emit_price_pressure_signal`.
* **FR-7.2 (Spatial Cities, Zones & Open-Economy Border):** The system shall support multi-city/zone spatial graphs (e.g., 5 cities with downtown, commercial, and suburban zones tracking parcel development, urbanization rates, and rent per area) as well as a modular **External Sector** for open-economy trade, exchange rates, tariffs, and cross-border flows when enabled.

### 3.8 Composable Institutions & Typed Function Interfaces
* **FR-8.1 (Institution Entities):** Users shall create institutions (e.g., Housing Bank, Commercial Bank, Central Bank, Treasury, Public Housing Agency) with dedicated balance sheets and governance parameters.
* **FR-8.2 (Typed Institutional Function Interfaces):** Institutional capabilities shall be attached as modular functions declaring explicit `inputs`, `preconditions`, `ledger_permissions`, `proposed_mutations`, and `failure_modes`, including:
  * `deposit_and_reserve_management`;
  * `loan_origination_and_servicing` (e.g., once-per-lifetime eligibility, income-multiple caps, amortization);
  * `property_rental_and_rebate_escrow` (collecting rent, tracking cumulative tenant credit toward property claim, or refunding a configured percentage such as 90% upon external purchase while retaining the remainder);
  * `fee_spread_and_margin_retention`.

### 3.9 Visual Rule Engine & Complete Fuzzy Logic Semantics
* **FR-9.1 (Visual Rule Builder & Persistent Ordering):** Users shall author rules visually using `Phase Hook` + `Condition(s)` + `Action/Mutation` blocks. Rules shall carry **persistent UUIDs**, explicit numeric priorities, and deterministic lexicographical ID tie-breaking (independent of file import or creation order).
* **FR-9.2 (`Evaluate -> Propose -> Commit` Execution):** Within each scheduled phase:
  1. **Evaluate:** All active rules for that hook read a frozen snapshot of current state;
  2. **Propose:** Triggered rules emit typed `ProposedMutation` objects without mutating state mid-pass;
  3. **Resolve & Commit:** The conflict resolver merges/clamps proposals according to target policies (`min_cap`, `max_floor`, `additive_delta`, `weighted_blend`, `priority_override`) and commits validated mutations atomically. Unbounded recursive rule loops are structurally prohibited.
* **FR-9.3 (Complete Fuzzy & Crisp Algebra):** Rules shall support both crisp boolean conditions and fuzzy membership curves ($\mu \in [0.0, 1.0]$ via triangular, trapezoidal, or linear ramp functions) with explicit user-selectable operators:
  * **Conjunction (`AND`):** `min` (Gödel) or `product` (algebraic);
  * **Disjunction (`OR`):** `max` or `probabilistic_sum` ($\mu_1 + \mu_2 - \mu_1\mu_2$);
  * **Negation (`NOT`):** $1 - \mu$;
  * **Multi-Rule Aggregation:** `max`, `bounded_sum`, or `weighted_average`;
  * **Crisp Constraint Dominance:** Hard legal caps/floors always clamp fuzzy outputs after aggregation.

### 3.10 Configurable Simulation Calendar & Phase Pipeline — FR-11
* **FR-10.1 (Multi-Frequency Calendar):** Users shall configure the base tick unit (e.g., `1 day`, `1 week`, `1 month`) and assign execution frequencies to sub-processes (e.g., goods clearing daily, wages/rent/loan service monthly, demographic aging annually).
* **FR-10.2 (Explicit Versioned Phase Sequence):** Each tick shall execute an explicit, inspectable phase pipeline:
  1. `Time & Demographics` (aging, life-stage transitions, births/deaths/migration);
  2. `Information & Expectations` (updating local price/wage views);
  3. `Agent Planning & Decisions` (consumption, labor, housing, and production plans);
  4. `Policy & Institutional Hooks` (`Evaluate -> Propose -> Commit` taxes, subsidies, credit eligibility, regulations);
  5. `Production & Resource Transformation` (input consumption, output creation, depreciation);
  6. `Market Matching & Price Discovery` (order submission, allocation, clearing);
  7. `Atomic Settlement & Insolvency Waterfall` (transfers, title changes, debt service, arrears/default);
  8. `Three-Tier Validation & Causal Tracing` (audits and event logging);
  9. `Telemetry & Boundary Checkpoint` (UI metrics and safe persistence).

### 3.11 Scientific Experimentation, Validation & Causal Traceability — FR-12 & FR-13
* **FR-11.1 (Reproducibility Contract):** Every run shall record a complete reproducibility bundle: engine version, kernel/module versions, Assumption Manifest hash, PRNG algorithm ID, full PRNG internal state, stable entity ordering rules, and numeric precision mode.
* **FR-11.2 (Controlled Experiment Suite — FR-12):** The system shall support:
  * **Paired-Seed Counterfactuals:** Running baseline vs. intervention scenarios with synchronized PRNG streams so differences reflect policy changes rather than random noise;
  * **Multi-Seed Replicates & Parameter Sweeps:** Computing mean, median, standard deviation, and percentile bands across seeds;
  * **Rule Ablation & Intervention Diffs:** Automatically recording every configuration delta between compared scenarios;
  * **Optional Reference Data Import:** Importing CSV/JSON historical time series for visual overlay and calibration comparison.
* **FR-11.3 (Three-Tier Validation Suite):**
  1. **Accounting Validation:** Double-entry balance, stock-flow consistency, conservation/creation bounds, and absence of `NaN`/invalid balances;
  2. **Mechanism Validation:** Verifying atomic settlement, market clearing invariants, and rule constraint compliance;
  3. **Economic Plausibility Diagnostics:** Configurable sanity probes (e.g., flagging zero production alongside positive consumption, or unbacked money drift).
* **FR-11.4 (Causal Event Tracing — FR-13):** The engine shall maintain a configurable ring-buffer/filtered log of significant economic events (defaults, evictions, housing claims, rule caps triggered, price spikes) linking causes, rules, counterparties, and balance-sheet impacts.

### 3.12 Scale Tiers, CPU Budget Pacing & Boundary Checkpoints
* **FR-12.1 (Explicit Scale Benchmarks vs. Safety Ceiling):** The specification separates **Verified Benchmark Tiers** (e.g., `100`, `1,000`, `10,000`, and `50,000` agents with profiled ms/tick and RAM targets) from configurable **Safety Stop Caps** (e.g., halting automatically if population reaches `2,000,000` or ticks reach `max_ticks`).
* **FR-12.2 (Transport & CPU Budget Pacing):** The UI shall provide `Play`, `Pause`, `Step`, and **CPU/Resource Pacing controls** (`max_compute_ms_per_batch`, `cooldown_ms` yield interval, `ticks_per_batch`, and `low_resource_mode`) to throttle sustained client CPU load and keep weak devices responsive.
* **FR-12.3 (Boundary-Only Checkpoints & Home-Server Persistence):**
  * Checkpoints shall be captured **only at the Post-Validation tick boundary** (never mid-settlement) as atomic snapshots containing the Assumption Manifest, rule/institution schemas, full PRNG state, entity/asset/ledger state, and SHA-256 checksum.
  * Periodic background autosaves to the home server shall protect against abrupt browser tab closure, allowing reliable resumption across sessions or days.

---

## 4. Non-Functional Requirements

* **NFR-1 (Client Performance & Benchmark Instrumentation):** The Web Worker + WebAssembly engine shall include built-in profiling (median/95th-percentile tick time, peak heap memory, serialization duration) and maintain responsive UI frame rates via cooperative batch yielding.
* **NFR-2 (Lightweight Home-Server Footprint):** The home server shall operate with minimal CPU/RAM overhead, enforcing request size limits, schema validation, atomic file/DB writes, concurrent-write locking, and gzip/binary compression for checkpoints.
* **NFR-3 (Tiered Reproducibility Guarantees):** The system shall guarantee bit-exact reproducibility within identical runtime environments and document cross-browser floating-point determinism guarantees via standardized IEEE-754 math and deterministic iteration order.
* **NFR-4 (Security & Sandboxed Rules):** Home-server endpoints shall support authentication, HTTPS for remote access, CSRF protection, and strict payload bounds. User rules shall execute exclusively as validated declarative ASTs—never via `eval()` or arbitrary code execution.

---

## 5. Phased Implementation Roadmap

1. **Phase 0 — Formal Economic Kernel & Accounting Spec:** Finalize double-entry balance sheets, three-axis monetary rules, asset/title/encumbrance model, insolvency waterfall, and the Assumption Manifest schema.
2. **Phase 1 — Minimal Working Kernel Prototype:** Implement typed entity stores, single consumable good, Leontief production, labor/wages, basic market clearing, deterministic PRNG, and accounting audits.
3. **Phase 2 — Financial Institutions & Insolvency Engine:** Add banks, deposit creation vs. reserve lending, interest, arrears, collateral seizure, and equity write-offs.
4. **Phase 3 — `Evaluate -> Propose -> Commit` Rule & Fuzzy Engine:** Implement persistent rule ordering, conflict resolution, complete fuzzy operators, visual builder, and causal event tracing.
5. **Phase 4 — Spatial Zones, Housing & Custom Institutional Functions:** Add multi-city/zone maps, parcels, rentals, single-home constraints, rent-to-claim & rent rebates, and once-in-a-lifetime income-scaled loans.
6. **Phase 5 — Scientific Experimentation, Checkpointing & Scale Profiling:** Add paired-seed counterfactuals, multi-seed sweeps, boundary autosave checkpoints to the home server, open-economy module, and Wasm performance profiling across benchmark tiers.

---

## 6. Acceptance Criteria

* **AC-1 (Assumption Transparency & Reproducibility):** Exporting a run's Assumption Manifest, rule graph, and PRNG state and re-running it produces identical tick-by-tick trajectories and identical SHA-256 boundary checkpoints.
* **AC-2 (Balance-Sheet & Insolvency Integrity):** Across multi-year runs involving loans, defaults, evictions, rent rebates, and write-offs, every entity balance sheet satisfies $\text{Assets} = \text{Liabilities} + \text{Equity}$ at every tick boundary with zero accounting audit errors.
* **AC-3 (Loop-Free Fuzzy & Crisp Rule Composition):** Conflicting crisp caps and fuzzy rules on the same target evaluate deterministically in a single `Evaluate -> Propose -> Commit` pass without infinite loops, import-order drift, or `NaN` values.
* **AC-4 (Paired-Seed Experimentation):** Running a baseline scenario and a modified law scenario using paired seeds isolates policy effects and generates comparative summary statistics and causal event traces.
* **AC-5 (Paced Execution & Safe Multi-Day Resume):** A simulation started from a small seed runs under CPU budget pacing, survives abrupt tab closure via periodic home-server boundary autosaves, and resumes cleanly on a subsequent day.