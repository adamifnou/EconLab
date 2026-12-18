# Software Requirements Specification (SRS)
# EconLab

**Version:** 1.3  
**Status:** Baseline specification, revised for growth over decades  
**Date:** December 10, 2026  
**Product:** General-Purpose Reprogrammable Economics Simulation Framework

---

# 1. Executive Summary

## 1.1 Product Vision

EconLab is a general-purpose framework for creating, executing, modifying and analyzing computational economic simulations.

Its purpose is to let users construct different economic systems by combining configurable agents, resources, production processes, markets, financial systems, institutions and rules.

EconLab must not enforce a particular economic doctrine. It should support market-based, centrally planned, cooperative, barter-based and mixed economic arrangements through explicit, interchangeable mechanisms.

The framework must make the assumptions behind every simulation visible, configurable and reproducible.

The central design principle is:

**The kernel guarantees consistency. The model defines the economy.**

The kernel manages entities, resources, state transitions, scheduling, transactions and execution integrity. Economic mechanisms define how agents behave, how resources are allocated, how production occurs and how institutions operate.

## 1.2 Primary Objectives

EconLab shall:

1. Provide a coherent foundation for modeling economic systems.
2. Allow users to create and modify economic models without changing the engine.
3. Support configurable agents with attributes, life cycles, jobs and behavioral models.
4. Support physical resources, assets, production, consumption and exchange.
5. Support different monetary systems, financial institutions and accounting models.
6. Provide configurable markets and alternative resource-allocation mechanisms.
7. Provide a visual rule and institutional configuration system.
8. Support spatial and regional economic modeling.
9. Provide transparent accounting, diagnostics and economic event tracing.
10. Support reproducible experiments, scenario comparisons and long-running simulations.
11. Execute simulations locally in a browser, with optional remote persistence.

## 1.3 Non-Objectives

The initial product is not intended to:

- Predict the real economy with guaranteed accuracy.
- Implement every known economic theory.
- Support millions of agents before performance has been demonstrated.

Larger populations and additional theories may be explored in future versions.

Executing arbitrary user-provided code is permanently out of scope (see 11.6).

---

# 2. Foundational Design Principles

## 2.1 Model Neutrality

The framework shall not assume that markets, money, private ownership, employment, banks or profit maximization are universal requirements.

These concepts must be implemented as optional economic mechanisms.

The kernel must run with none of them loaded. It knows only entities, resources, assets, holders, transactions, events and time. A holder is the entity that currently controls a resource or asset; it implies no legal ownership. Shared resources are held by an entity representing the commons.

The framework must support non-monetary transfers, administrative allocation and resource distribution without requiring artificial financial transactions.

## 2.2 Explicit Assumptions

Every simulation must declare its active economic mechanisms through a versioned Model Manifest.

Section 15.1 defines its contents.

No important economic behavior should be silently introduced by the engine.

## 2.3 Separation of Concerns

The system must distinguish:

- Economic state from financial accounting.
- Physical resources from financial assets.
- Asset ownership from asset possession and use.
- Economic events from financial transactions.
- Agent decisions from institutional policies.
- Market matching from price formation.
- Simulation execution from experiment analysis.

## 2.4 Deterministic Execution

Given the same initial state, configuration, engine version and random state, the engine must produce the same results within its declared reproducibility environment.

Determinism must be an architectural requirement rather than an optional feature added later.

## 2.5 Progressive Complexity

The framework must remain usable with a small number of components.

A user should be able to create a simple economy with a few agents and one good without configuring banking, fuzzy logic, spatial graphs or complex institutions.

Advanced functionality must be introduced through optional modules.

---

# 3. System Architecture

## 3.1 Architectural Overview

EconLab shall use seven logical layers.

### Layer 1 — Authoring and Experimentation

Responsible for the user interface.

Components:

- Scenario editor.
- Agent and entity editor.
- Resource and asset editor.
- Production configuration.
- Market configuration.
- Institution editor.
- Visual rule builder.
- Model Manifest editor.
- Experiment manager.
- Results dashboard.
- Event and causal trace explorer.

### Layer 2 — Model Definition

Contains declarative definitions describing an economic simulation.

Components:

- Entity schemas.
- Resource definitions.
- Agent classes.
- Behavioral model configurations.
- Production functions.
- Market profiles.
- Institution definitions.
- Rule definitions.
- Time configuration.
- Model Manifest.

### Layer 3 — Economic Kernel

Provides the foundational capabilities required by all simulations.

The kernel shall manage:

- Entity identity and lifecycle.
- Resource and asset state.
- Economic events.
- Transaction lifecycle.
- State transitions.
- Scheduling.
- Deterministic random number generation.
- Validation.
- Atomic state commits.

The kernel must not directly implement specific economic policies, and must not contain money, accounting, ownership law, markets or banking.

**Module state and invariants.** A module may own its own state (for example, account balances) and register invariants over it. The kernel commits module state in the same atomic transaction as kernel state, and rejects the transaction if any registered invariant fails. The kernel enforces these invariants without knowing what they mean.

### Layer 4 — Economic Mechanisms

Contains interchangeable implementations of economic behavior.

Two main categories are required.

**Real economy mechanisms:**

- Production.
- Consumption.
- Labor.
- Resource allocation.
- Markets.
- Housing.
- Spatial economics.
- External trade.

**Financial and legal mechanisms:**

- Money creation.
- Financial accounting.
- Banking.
- Credit and loans.
- Interest.
- Debt resolution.
- Ownership and property rights.

### Layer 5 — Rules and Institutions

Provides configurable mechanisms that modify economic behavior.

Examples:

- Minimum wage.
- Maximum rent.
- Income taxation.
- Subsidies.
- Loan eligibility.
- Production restrictions.
- Rent-to-own arrangements.
- Property ownership limits.

Rules and institutions must use defined kernel interfaces and must not directly modify internal engine state.

### Layer 6 — Validation and Scientific Analysis

Responsible for:

- Accounting validation.
- Physical resource validation.
- Mechanism validation.
- Model diagnostics.
- Event tracing.
- Reproducibility.
- Scenario comparisons.
- Statistical analysis.

### Layer 7 — Runtime and Persistence

Responsible for:

- Browser execution.
- Web Worker communication.
- WebAssembly execution of the engine.
- Resource pacing.
- Checkpoint serialization.
- Local persistence.
- Optional home-server persistence.

## 3.2 Architectural Dependency Rules

The following dependency rules are mandatory:

1. The kernel must not depend on specific economic mechanisms.
2. Economic mechanisms must interact with the kernel through documented interfaces.
3. Rules must not bypass transaction validation.
4. Financial accounting must not be used as a substitute for physical resource tracking.
5. The user interface must not directly modify simulation state.
6. Persistence must serialize the complete simulation state required for deterministic resumption.
7. Optional modules must not become mandatory dependencies of the core.

---

# 4. Core Economic Data Model

## 4.1 Entity Model

The engine shall support persistent entities representing economic actors and institutions.

The kernel defines a single generic entity. Entity types are declared by the model or its modules; examples are individual, household, firm, cooperative, government, bank and external entity. The kernel must give no entity type special treatment.

Entities must have:

- Stable unique identifiers.
- Entity type.
- Creation timestamp or simulation tick.
- Lifecycle status.
- Typed properties.
- Relationships.
- Optional location.
- Optional module-owned state, such as financial accounts.

The architecture must allow new entity types without modifying the kernel.

## 4.2 Entity Lifecycle

The engine shall support:

- Creation.
- Activation.
- Deactivation.
- Death or dissolution.
- Archiving.

Deleting an entity must not silently destroy its outstanding financial obligations, contracts or asset references.

The system must define how these relationships are resolved during entity termination.

## 4.3 Typed Properties

Users shall be able to extend entity schemas.

Supported initial types:

- Boolean.
- Integer.
- Floating-point number.
- String.
- Enumeration.
- Entity reference.
- Optional/null value.

Every custom property must define:

- Name.
- Type.
- Default value.
- Unit, when applicable.
- Mutability.
- Validation constraints.

Schema versions must be recorded so existing simulations can be migrated safely.

## 4.4 Resources

Resources represent physical or non-physical economic quantities.

Examples:

- Food.
- Energy.
- Water.
- Raw materials.
- Labor services (a non-storable flow).
- Housing services (a non-storable flow).

A resource definition must specify:

- Resource identifier.
- Unit of measurement.
- Whether it is consumable, durable or renewable.
- Whether it can be stored.
- Whether it can be transformed.
- Whether it can be transferred.
- Whether it is location-dependent.

Inventory is a stored stock of a resource, not a resource itself. Land, machines and buildings are assets.

The system must distinguish resources from the assets that provide access to or control over those resources.

## 4.5 Assets and Rights

The kernel records an asset's physical state and its holder. Optional modules may add further information, and must keep the following concepts distinct:

1. Physical state (kernel).
2. Economic possession or use: the holder (kernel).
3. Legal ownership (property-rights module).
4. Financial encumbrances (property-rights module).
5. Valuation information (financial module).

Examples of encumbrances include:

- Mortgages.
- Liens.
- Leases.
- Security interests.
- Contractual claims.

When a property-rights module is active, ownership must be independent of possession and use. When none is active, the holder has authority over the asset.

## 4.6 Stock and Flow Representation

The engine must distinguish accumulated quantities from period-based activity.

Examples:

| Stock | Flow |
|---|---|
| Inventory | Production and consumption |
| Capital | Investment and depreciation |
| Debt | Borrowing and repayment |
| Money supply | Issuance and destruction |
| Population | Births, deaths and migration |
| Natural resources | Extraction and regeneration |
| Wealth | Income, expenditure and capital gains |

For applicable resources, the engine must validate:

`Closing Stock = Opening Stock + Inflows - Outflows`

The kernel performs this validation for resources, independently of financial accounting. Debt, money supply and wealth are stocks owned and validated by financial modules.

Non-storable resources have a closing stock of zero: any unused amount expires as an outflow.

---

# 5. Economic Events and Transactions

## 5.1 Economic Events

The kernel uses one path for every change of state:

`Command → Transaction → Event`

- A **command** requests an operation. Scheduled operations, agent decisions and rule proposals are all commands.
- A **transaction** validates one or more commands and commits them atomically. It may be physical, financial or both. No state may change outside a transaction.
- An **event** is the immutable record of a committed change. Events never change state themselves.

A failed transaction changes no economic state, but may be logged for diagnostics.

An economic event records a change in economic state.

Examples:

- Production.
- Consumption.
- Resource extraction.
- Resource transformation.
- Asset depreciation.
- Migration.
- Employment.
- Ownership transfer.

Economic events must be recorded whether or not the transaction had a financial component.

## 5.2 Transaction Lifecycle

The engine shall provide a standard transaction lifecycle:

1. Creation.
2. Validation.
3. Reservation of required resources.
4. Authorization.
5. Settlement or execution.
6. State commitment.
7. Event recording.

Transactions may fail because of:

- Insufficient resources.
- Invalid ownership.
- Contract restrictions.
- Insufficient funds.
- Institutional restrictions.
- Conflicting operations.
- Failed preconditions.

Failed transactions must not leave partially modified state.

## 5.3 Atomic Operations

Operations involving multiple entities or accounts must be committed atomically.

Example: A property purchase may involve:

- Buyer cash.
- Seller cash.
- Property title.
- Buyer mortgage liability.
- Bank loan asset.
- Contractual records.

Either all applicable changes occur, or none do.

## 5.4 Transaction Isolation

The engine must define how concurrent or competing proposals are resolved.

The initial implementation may use deterministic sequential transaction processing.

The architecture must nevertheless allow future batch validation and atomic transaction groups.

---

# 6. Financial System and Accounting

## 6.1 Financial Accounting

Financial accounting shall be an optional standard module. It is not part of the kernel.

It registers its identities as kernel invariants (see Layer 3), so that when it is active the kernel rejects any transaction that violates them. Models without it carry no accounts or balance sheets.

All of section 6 applies only when the relevant financial modules are active.

Entities that participate in the financial system may maintain:

- Assets.
- Liabilities.
- Equity.
- Income.
- Expenses.
- Monetary accounts.

Financial transactions must generate balanced accounting entries.

The fundamental balance-sheet identity is:

`Assets = Liabilities + Equity`

Every financial transaction must preserve accounting consistency.

## 6.2 Monetary Regimes

The framework shall support interchangeable monetary mechanisms.

Initial supported models:

1. Fixed monetary supply.
2. Commercial bank deposit creation.
3. Sovereign issuance and destruction.
4. Configurable hybrid systems.

A non-monetary economy is not a monetary regime: it is a model with no monetary module loaded. Barter and administrative distribution are allocation mechanisms (section 9).

Money creation, settlement and monetary authority must be represented as separate but compatible configuration dimensions.

The system must validate incompatible configurations before execution.

### Institutions that issue money

Under sovereign issuance, an institution named in the manifest, such as a central bank, can create and destroy money. The manifest must set:

- How much it issues or withdraws, and when.
- Who receives new money first, since this affects who gains from it.

The total amount of money must always equal what institutions have issued minus what they have destroyed. Nothing else may create or destroy money, and each issue must be recorded in an event. Banks that create money by lending come later, with banking (6.4).

## 6.3 Settlement Mechanisms

Initial settlement mechanisms:

- Physical or bearer money.
- Central reserve settlement.
- Bilateral credit clearing.
- Direct account transfers.

Each mechanism must define:

- Settlement participants.
- Settlement assets.
- Settlement authority.
- Required accounts.
- Failure behavior.
- Accounting entries.

## 6.4 Banking and Credit

Banking must be implemented as an optional mechanism.

Initial capabilities:

- Deposit accounts.
- Loan origination.
- Interest accrual.
- Loan repayment.
- Collateral.
- Reserve management.
- Capital requirements.
- Default processing.

The system must distinguish loan creation from the transfer of existing deposits.

For example, a commercial bank issuing a loan may create a corresponding deposit liability.

## 6.5 Insolvency and Default

The system must distinguish:

- Liquidity insolvency.
- Balance-sheet insolvency.
- Contractual default.
- Bankruptcy or resolution.

A configurable debt-resolution process must support:

- Arrears.
- Grace periods.
- Restructuring.
- Penalty interest.
- Collateral seizure.
- Asset liquidation.
- Debt write-off.
- Loss allocation.

Debt must not disappear automatically when an agent defaults.

Payment priorities must be configurable through contractual and institutional rules.

---

# 7. Agents and Behavioral Models

## 7.1 Agent Architecture

Agents are entities capable of making decisions through configurable behavioral modules.

An agent may have:

- Resources.
- Needs.
- Preferences.
- Income.
- Wealth.
- Obligations.
- Expectations.
- Information access.
- Decision policies.

The kernel must not assume that every agent maximizes utility or profit.

## 7.2 Behavioral Models

Initial behavioral model types:

1. Priority-based heuristic.
2. Threshold and rule-based behavior.
3. Budget-constrained allocation.
4. Utility maximization.
5. Bounded rationality.
6. Randomized behavior.
7. User-defined declarative rules.

Each behavioral model must declare:

- Required inputs.
- Decision outputs.
- Constraints.
- Information dependencies.
- Randomness requirements.
- Failure behavior.

Advanced optimization models must define solver limits and behavior when no feasible solution exists.

## 7.3 Information and Expectations

Agents must not automatically have access to all simulation information.

The system shall support configurable information views.

Examples:

- Local market prices.
- Available job listings.
- Historical average prices.
- Household income.
- Public policy announcements.
- Sampled market information.

Expectations may use:

- Fixed values.
- Moving averages.
- Historical trends.
- Rule-based projections.
- Randomized expectations.

## 7.4 Needs and Preferences

The framework shall allow users to define:

- Basic needs.
- Optional consumption.
- Preferences.
- Priority levels.
- Budget constraints.
- Substitution behavior.

The framework must not impose a universal hierarchy of human needs.

Such hierarchies must be configurable.

## 7.5 Demographics and Lifecycle

The framework shall support:

- Birth and entry.
- Aging.
- Life stages.
- Employment eligibility.
- Retirement.
- Death and exit.
- Inheritance.
- Migration.

Life-cycle transitions must be configurable and scheduled.

Where life-cycle mechanisms are active:

- Each person is an entity with a birth date, and may belong to a household. A household is what shares a home and a budget.
- The chances of birth and death depend on age, and are set in the manifest, so that real figures can be used.
- When a person dies, everything they hold passes to heirs in the same transaction. Without heirs, it goes to a recipient the manifest names. Nothing may be lost or frozen.
- Children are born with nothing, and a household with no members left closes.

---

# 8. Production and Resource Transformation

## 8.1 Production Model

Firms and other producers shall transform resources into outputs through pluggable production mechanisms.

Initial production models:

- Fixed input-output recipes.
- Linear production.
- Leontief production.
- Cobb-Douglas production.
- Capacity-constrained production.

A general representation may be:

`Q = A × f(K_services, L, M)`

Where:

- Q: Output.
- A: Productivity.
- K_services: Capital services.
- L: Labor services.
- M: Intermediate materials.

## 8.2 Capital and Intermediate Inputs

The engine must distinguish:

- Capital stock.
- Capital services.
- Intermediate consumption.
- Labor services.
- Productive capacity.
- Investment.
- Depreciation.

Capital must not be consumed as if it were an ordinary intermediate material unless the configured mechanism explicitly models that behavior.

Capital stock evolves through investment and depreciation:

`K(t+1) = K(t) + Investment - Depreciation`

## 8.3 Production Constraints

Production models must support:

- Resource availability.
- Labor availability.
- Capital capacity.
- Working capital.
- Inventory requirements.
- Production costs.
- Waste and by-products.

Production must not create physical resources without an explicit transformation, import or creation mechanism.

## 8.4 Inventory Management

Producers must be able to configure:

- Input inventories.
- Output inventories.
- Minimum stock levels.
- Maximum capacity.
- Storage costs.
- Spoilage.
- Stock replenishment policies.

## 8.5 Business Lifecycle

The framework shall support businesses that:

- Are founded, with starting money paid by their founders.
- Have owners, who receive the profits.
- Grow, by hiring more and investing in capacity.
- Shrink, when sales fall.
- Close, handing what is left to their owners.
- Go bankrupt, when they cannot pay their debts (6.5).

The conditions for each must be configurable. Until debts exist, a business can only close.

---

# 9. Markets and Resource Allocation

## 9.1 General Allocation Interface

The framework must support both market-based and non-market resource allocation.

Allocation mechanisms shall operate through a common interface.

Initial mechanisms:

- Posted-price exchange.
- Double auction.
- Uniform-price auction.
- Bilateral negotiation.
- Central administrative allocation.
- Proportional allocation.
- Priority-based allocation.
- Seeded randomized allocation.

## 9.2 Market Mechanisms

A market profile must define:

- Participants.
- Goods or services exchanged.
- Access requirements.
- Order submission.
- Matching and allocation.
- Price formation.
- Settlement.
- Unfilled-order disposition.

Market profiles must prevent incompatible stage combinations.

For example, a uniform-price auction must define its own allocation and price-discovery semantics.

Advanced users may replace individual stages where the combination is explicitly supported.

Price formation must include at least:

- Fixed prices, set in the manifest.
- Adjusting prices, which each seller raises when it sells out and lowers when goods are left unsold. Wages adjust in the same way.

## 9.3 Labor Markets

Labor markets must support:

- Job postings.
- Worker availability.
- Eligibility.
- Skills.
- Compensation.
- Matching.
- Employment contracts.
- Unemployment.
- Job termination.

Labor must be modeled as a service over time rather than an ordinary physical inventory item.

## 9.4 Housing Markets

Housing must support:

- Rental listings.
- Property sales.
- Occupancy.
- Ownership.
- Mortgages.
- Rent obligations.
- Housing capacity.
- Spatial location.

Housing allocation must be configurable independently from ordinary goods markets.

## 9.5 Allocation Diagnostics

The system should provide:

- Unmet demand.
- Unfilled supply.
- Allocation rate.
- Waiting time.
- Allocation concentration.
- Distribution by agent category.

Randomized allocation must not be presented as automatically fair.

---

# 10. Institutions and Policies

## 10.1 Institution Model

Institutions are configurable entities that implement economic functions and policies.

Examples:

- Government.
- Central bank.
- Commercial bank.
- Housing bank.
- Public housing agency.
- Cooperative.
- Regulatory authority.

Institutions may have their own balance sheets, resources, obligations and governance rules.

## 10.2 Institutional Function Interface

Every institutional function must declare:

- Function identifier and version.
- Inputs.
- Preconditions.
- Required permissions.
- Proposed state changes.
- Financial transactions.
- Execution phase.
- Failure behavior.

Institutional functions must not bypass transaction validation or accounting controls.

## 10.3 Policy Mechanisms

The framework shall support configurable policies including:

- Taxation.
- Subsidies.
- Price controls.
- Wage regulations.
- Rent controls.
- Credit restrictions.
- Public investment.
- Resource allocation.
- Ownership restrictions.

Policies must be represented as configurable mechanisms rather than hardcoded engine behavior.

Every policy must declare an announcement tick and an effective tick. The effective tick must not be earlier than the announcement tick, and defaults to it. Agents may learn of a policy from its announcement, but it must not be applied before its effective tick.

## 10.4 Example Institutional Configuration

The system should eventually support a closed housing economy containing:

- Citizens.
- Housing units.
- A state housing bank.
- Rental contracts.
- Rent-to-claim arrangements.
- Income-scaled loans.
- Rent rebates.
- Property transfers.

This is a demonstration scenario, not a mandatory kernel model.

---

# 11. Rule Engine

## 11.1 Purpose

The rule engine allows users to modify economic behavior without implementing new engine modules.

It must support deterministic, declarative rules.

## 11.2 Rule Structure

Each rule must contain:

- Persistent unique identifier.
- Name and description.
- Activation status.
- Execution phase.
- Priority.
- Conditions.
- Actions.
- Constraints.
- Conflict-resolution policy.

## 11.3 Rule Execution

The engine shall implement:

`Evaluate → Propose → Resolve → Commit`

**Evaluate:** Rules read a consistent snapshot of the relevant simulation state.

**Propose:** Rules generate structured proposals, submitted as commands (see 5.1).

**Resolve:** The engine validates and resolves conflicts.

**Commit:** Validated changes are applied atomically as transactions.

Rules must not directly modify simulation state during evaluation.

## 11.4 Conflict Resolution

Two types of conflict must be supported.

**State-variable conflicts:**

- Minimum.
- Maximum.
- Addition.
- Weighted combination.
- Priority override.

**Transactional conflicts:**

- Insufficient resources.
- Competing claims.
- Conflicting transfers.
- Shared budget constraints.
- Ownership conflicts.

Transactional proposals must be validated as complete operations or atomic groups.

## 11.5 Fuzzy Rules

The system should support fuzzy conditions as an optional extension.

Initial membership functions:

- Triangular.
- Trapezoidal.
- Linear ramp.

Operators:

- AND: minimum or product.
- OR: maximum or probabilistic sum.
- NOT: one minus membership.

Fuzzy evaluation must distinguish:

1. Membership calculation.
2. Condition aggregation.
3. Action intensity.
4. Conflict resolution.
5. Hard constraint enforcement.

Hard constraints must take precedence over fuzzy outputs.

Missing values and undefined conditions must have explicit behavior.

## 11.6 Rule Safety

Rules must execute as validated declarative expressions or abstract syntax trees.

Arbitrary JavaScript or server-side code execution is prohibited.

The engine must enforce:

- Execution limits.
- Recursion prevention.
- Valid property references.
- Type validation.
- Numeric bounds.
- Deterministic ordering.

---

# 12. Simulation Time and Execution

## 12.1 Simulation Calendar

The system must support configurable time units.

Examples:

- Hour.
- Day.
- Week.
- Month.
- Year.

Different processes may execute at different frequencies.

For example:

- Production: daily.
- Market clearing: daily.
- Rent payments: monthly.
- Loan payments: monthly.
- Demographic aging: annually.

Modules must not assume that a tick is a day. The manifest sets the length of a tick and how often each process runs, and a rate must give equivalent results on average however often it is applied.

## 12.2 Phase Pipeline

The kernel executes an ordered list of phases declared in the Model Manifest and attaches no economic meaning to them. A phase with no active module is skipped.

The default sequence shall be:

1. Time advancement and release of scheduled commands.
2. Demographic transitions.
3. Policy announcements and institutional decisions.
4. Information and expectations.
5. Agent planning.
6. Production and resource transformation.
7. Allocation and market clearing.
8. Settlement and contractual obligations.
9. Insolvency and default resolution.
10. Tick validation and event-log finalization.
11. Metrics and checkpointing.

The sequence must be versioned.

Modules may register extension points subject to documented phase dependencies.

Policies are announced before agents update their information and plan, so agents can react in the same tick, subject to their information views (7.3). Delays between announcement and application are set per policy (10.3).

A mechanism must declare whether its effects apply immediately or in a subsequent phase or tick.

## 12.3 Event System

Commands, transactions and events are defined in 5.1.

Events must have:

- Unique identifiers.
- Event types.
- Simulation timestamp.
- Source entity.
- Related entities.
- Causal references.
- Stable ordering information.

The event system must prevent uncontrolled recursive event generation and define duplicate-event handling.

## 12.4 Execution Controls

The user interface shall provide:

- Play.
- Pause.
- Step.
- Reset.
- Simulation speed.
- Tick limit.
- Compute budget.
- Low-resource mode.

Simulation pacing must control execution workload, not claim to guarantee CPU temperature.

---

# 13. Spatial and Regional Economics

## 13.1 Spatial Model

The framework shall support optional spatial organization.

Initial concepts:

- Country.
- Region.
- City.
- Zone.
- Parcel.
- Building.

Entities and assets may be assigned to locations.

## 13.2 Spatial Relationships

The system should support:

- Distance.
- Connectivity.
- Transportation cost.
- Migration.
- Local resource availability.
- Regional price differences.
- Regional employment.
- Land-use changes.

The initial implementation may use a simplified graph-based spatial model.

## 13.3 Housing and Urban Development

Future housing modules should support:

- Construction.
- Land availability.
- Property development.
- Density.
- Rent per area.
- Urbanization.
- Housing shortages.
- Regional inequality.

---

# 14. External Economy

The framework shall distinguish closed and open economic systems.

An optional external-sector module should support:

- Imports.
- Exports.
- External prices.
- Foreign currency.
- Exchange rates.
- Tariffs.
- Cross-border payments.
- External debt.
- Migration.

External transactions must be represented through explicit counterparties or external-sector accounts.

The initial implementation may use a simplified external sector with configurable external prices and trade balances.

---

# 15. Model Manifest and Module Compatibility

## 15.1 Model Manifest

Every simulation must contain a versioned Model Manifest.

The manifest shall declare:

- Engine version.
- Module versions.
- Active economic mechanisms.
- Entity schemas.
- Behavioral models.
- Information and expectation models.
- Demographic mechanisms.
- Production models.
- Allocation mechanisms.
- Monetary and financial configuration, if any.
- Ownership and property rules, if any.
- Institutional arrangements and rules, if any.
- External-sector configuration, if any.
- Simulation calendar and phase sequence.
- Initial conditions.
- Random seed configuration.

A mechanism category that is not used must be declared as absent rather than omitted.

The manifest must be exportable and inspectable.

A manifest must be loadable from a file, and saving and reloading it must preserve every value exactly, including whole numbers too large for a floating-point number. A loaded file is checked like any other manifest before a simulation starts.

## 15.2 Module Descriptors

Every module must declare:

- Unique identifier.
- Version.
- Required kernel capabilities.
- Dependencies.
- Provided interfaces.
- Configuration schema.
- Default parameters.
- Determinism characteristics.
- State serialization requirements.
- Checkpoint compatibility.

## 15.3 Compatibility Validation

Before a simulation starts, the engine must validate:

- Missing dependencies.
- Incompatible versions.
- Invalid configurations.
- Unsupported combinations.
- Missing required parameters.
- Invalid entity references.

The engine must reject incompatible configurations rather than silently modifying them.

## 15.4 Version Migration

Existing simulations must not silently change behavior after software updates.

The framework must support:

- Schema versioning.
- Explicit migration.
- Compatibility checks.
- Migration reports.
- Backup before migration.

---

# 16. Validation, Diagnostics and Observability

## 16.1 Financial Validation

When active, the financial modules must validate:

- Balanced accounting entries.
- Balance-sheet consistency.
- Authorized money creation.
- Settlement integrity.
- Debt and liability consistency.

## 16.2 Physical Resource Validation

The kernel must validate, for every model:

- Stock-flow consistency.
- Resource availability.
- Valid transformations.
- Inventory integrity.
- Resource depletion.
- Production feasibility.

## 16.3 Mechanism Validation

Each economic mechanism must define its own invariants.

Examples:

- Market allocation cannot exceed available supply.
- A transaction cannot transfer an asset without valid authority.
- Production cannot consume unavailable inputs.
- A loan must create valid corresponding financial entries.
- A property cannot have incompatible exclusive ownership claims.

## 16.4 Economic Diagnostics

Economic diagnostics must be conditional on the Model Manifest.

The system must distinguish:

**Error:** A violated invariant or invalid state.

**Warning:** A potentially problematic condition.

**Diagnostic:** An economically interesting outcome requiring interpretation.

An unconventional economic result must not automatically be classified as an error.

## 16.5 Event Traceability

The engine must record configurable significant events.

Examples:

- Production changes.
- Price spikes.
- Employment changes.
- Defaults.
- Evictions.
- Property transfers.
- Policy interventions.
- Resource shortages.

Events should link to the responsible rules, mechanisms, entities and transactions where applicable.

The system should provide an inspectable explanation of how major outcomes developed.

Event retention must be configurable to manage performance and memory.

---

# 17. Scientific Experimentation

## 17.1 Reproducibility

Every simulation must record:

- Initial state.
- Model Manifest.
- Engine version.
- Module versions.
- PRNG algorithm.
- Random stream identifiers and states.
- Entity ordering rules.
- Numeric execution mode.
- External inputs.

The system must provide deterministic replay within a declared execution environment.

Cross-platform bit-exact reproducibility must not be guaranteed until demonstrated through testing.

## 17.2 Randomness Architecture

The engine should support independent random streams for:

- Demographics.
- Agent decisions.
- Production.
- Market allocation.
- External shocks.

Where practical, random draws should be associated with stable entity and event identifiers to reduce accidental stream misalignment.

## 17.3 Experiment Management

The framework shall support:

- Multiple simulation seeds.
- Baseline and intervention scenarios.
- Paired-seed comparisons.
- Parameter sweeps.
- Rule ablation.
- Configuration comparison.
- Repeated experiments.

Results should include:

- Mean.
- Median.
- Standard deviation.
- Percentiles.
- Confidence intervals where statistically appropriate.

Paired-seed comparisons must be presented as variance-reduction methods, not automatic proof of causality.

## 17.4 Historical Data

Future versions should support importing external CSV and JSON data for:

- Historical comparison.
- Calibration.
- Parameter estimation.
- Visualization.

Imported data must remain distinguishable from simulated observations.

---

# 18. Runtime and Persistence

## 18.1 Client Runtime

The initial target runtime is a browser application.

Simulation execution must occur outside the main UI thread, preferably through Web Workers.

The engine runs as WebAssembly in the browser and may also run natively for development and large experiments (see ADR 0001).

The runtime must support:

- Responsive user interface.
- Batch execution.
- Cooperative yielding.
- Compute-budget pacing.
- Memory monitoring.
- Simulation interruption.

## 18.2 Checkpointing

A checkpoint must contain sufficient information to resume a simulation deterministically.

It must include:

- Model Manifest.
- Engine and module versions.
- Entity state.
- Resource state.
- State of every active module, such as financial accounts.
- Pending scheduled operations.
- Event-system state required for replay.
- Random generator state.
- Simulation time and phase information.

Checkpoints must be captured at safe, validated boundaries.

## 18.3 Checkpoint Validation

The system must validate:

- Schema compatibility.
- Checksum.
- Required module availability.
- State integrity.
- Version compatibility.

A failed checkpoint load must not partially overwrite the current simulation.

## 18.4 Autosave

The system should periodically save checkpoints.

Autosave configuration must define:

- Save interval.
- Maximum retained checkpoints.
- Storage destination.
- Failure behavior.
- Recovery-point objective.

The system must not promise that a browser tab closing unexpectedly will always trigger a final save.

## 18.5 Home Server

An optional lightweight home-server component may provide:

- Scenario storage.
- Checkpoint storage.
- Experiment artifact storage.
- Remote configuration access.

It must support authentication, encrypted remote transport, request validation, payload limits, atomic writes and concurrent-write protection.

The initial simulator must remain functional without the home server.

---

# 19. Non-Functional Requirements

## 19.1 Performance

Performance targets must be established through measured benchmarks.

The project must not claim support for a population size solely because a configurable maximum exists.

Benchmark reporting must include:

- Agent count.
- Tick duration.
- Median execution time.
- 95th-percentile execution time.
- Memory consumption.
- Checkpoint duration.
- UI responsiveness.
- Sustained execution behavior.

Suggested initial benchmark tiers:

| Tier | Population | Purpose |
|---|---:|---|
| Development | 100 | Functional testing |
| Initial target | 1,000 | First performance baseline |
| Medium | 10,000 | Optimization target |
| Advanced | 50,000 | Advanced benchmark |
| Scale target | 300,000 | Long-term target, first measured right after the Phase 1 kernel |

These are proposed targets, not verified capabilities.

### Long runs

Simulations may cover several decades. Therefore:

- The memory used by events must not grow with the length of the run. Older events are saved to disk or dropped.
- Each tick's cost must depend on the entities now alive, not on all that ever lived.
- Proposed target: 50 years of daily ticks, starting with 10,000 people and with every Phase 2 mechanism active, in under one hour on the user's Mac.

## 19.2 Reliability

The engine must:

- Detect invalid states.
- Reject invalid transactions.
- Recover from valid checkpoints.
- Preserve simulation state after failed operations.
- Report module execution errors.

## 19.3 Security

The system must:

- Validate all user configurations.
- Avoid arbitrary code execution.
- Sandbox rule evaluation.
- Authenticate remote access.
- Protect stored scenarios.
- Validate imported files.
- Enforce resource and payload limits.

## 19.4 Maintainability

Economic mechanisms must be independently testable.

The engine must provide stable interfaces and versioned module contracts.

The implementation must avoid coupling user-interface code to economic execution logic.

---

# 20. Functional Requirements Summary

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-01 | Entity and lifecycle management | P0 | 1 |
| FR-02 | Typed entity schemas | P0 | 1 |
| FR-03 | Resource and stock-flow management | P0 | 1 |
| FR-04 | Economic event system | P0 | 1 |
| FR-05 | Atomic transaction engine | P0 | 1 |
| FR-06 | Financial accounting module (optional at runtime) | P0 | 1 |
| FR-07 | Configurable simulation calendar | P0 | 1 |
| FR-08 | Deterministic execution and PRNG | P0 | 1 |
| FR-09 | Basic agent behavioral interface | P0 | 1 |
| FR-10 | Basic production mechanism | P0 | 1 |
| FR-11 | Basic resource allocation mechanism | P0 | 1 |
| FR-12 | Model Manifest and compatibility validation | P0 | 1 |
| FR-13 | Rule execution interface | P1 | 2 |
| FR-14 | Banking and credit mechanisms | P1 | 3 |
| FR-15 | Insolvency and debt resolution | P1 | 3 |
| FR-16 | Advanced market mechanisms | P1 | 3 |
| FR-17 | Institutional functions | P1 | 3 |
| FR-18 | Fuzzy rule evaluation | P2 | 4 |
| FR-19 | Spatial and housing modules | P2 | 4 |
| FR-20 | External economy | P2 | 4 |
| FR-21 | Experiment management | P2 | 5 |
| FR-22 | Causal event explorer | P2 | 5 |
| FR-23 | Remote persistence | P2 | 5 |
| FR-24 | Basic checkpointing | P0 | 1 |
| FR-25 | Ownership and property-rights module | P1 | 3 |
| FR-26 | Manifest files: save and load | P1 | 2 |
| FR-27 | Simple scenario editor | P1 | 2 |
| FR-28 | Money issued by institutions | P1 | 2 |
| FR-29 | Adjusting prices and wages | P1 | 2 |
| FR-30 | Population: birth, aging, death and inheritance | P1 | 2 |
| FR-31 | Business lifecycle | P1 | 2 (bankruptcy: 3) |
| FR-32 | Runs of several decades | P1 | 2 |
| FR-33 | Housing prices and city growth | P2 | 4 |
| FR-34 | Historical data and calibration | P2 | 5 |

Priority definitions:

- **P0:** Required for a coherent minimal economic simulation. Delivered in Phase 1.
- **P1:** Required for a meaningful extensible economic framework. Delivered in Phases 2–3.
- **P2:** Advanced capability or later-stage functionality. Delivered in Phases 4–5.

---

# 21. Acceptance Criteria

## AC-01 — Minimal Economic Simulation

The system can execute a basic economy containing:

- Multiple households.
- At least one producer.
- One consumable resource.
- Labor.
- Production.
- Resource allocation.
- Economic transfers, which need not be monetary.

The simulation completes without invalid resource states or accounting errors.

## AC-02 — Physical Resource Consistency

The engine correctly tracks resource creation, transformation, consumption and depletion.

It must reject unexplained negative inventories and invalid resource creation.

## AC-03 — Financial Integrity

When the financial accounting module is active, all financial transactions produce balanced entries.

Balance sheets remain consistent at every validated simulation boundary.

## AC-04 — Transaction Atomicity

A multi-entity operation either commits completely or has no effect.

## AC-05 — Reproducibility

Two executions using the same initial state, configuration, engine version and random state produce identical canonical simulation state within the supported reproducibility environment.

## AC-06 — Configurable Behavior

At least two different behavioral mechanisms can be used without modifying the kernel.

## AC-07 — Configurable Production

At least two production mechanisms can operate through the same production interface.

## AC-08 — Configurable Allocation

At least two allocation mechanisms can operate through the same allocation interface.

## AC-09 — Rule Execution

A declarative rule can read simulation state, propose a change, pass validation and commit without directly mutating the state during evaluation.

## AC-10 — Checkpoint Recovery

A simulation can be checkpointed, terminated, reloaded and resumed with the same final state as an uninterrupted execution.

## AC-11 — Invalid Configuration Rejection

The engine rejects incompatible modules, missing dependencies and invalid configurations before execution.

## AC-12 — Scientific Diagnostics

The engine can distinguish invalid states from warnings and model-dependent economic diagnostics.

## AC-13 — Kernel Neutrality

The minimal economy of AC-01 runs with no monetary, accounting, property-rights, market or banking module loaded, using administrative allocation, on an unmodified kernel.

## AC-14 — Manifest Files

A manifest saved to a file and loaded again is identical, and gives an identical simulation. A malformed file is refused with a reason, before execution.

## AC-15 — Configuration Without Code

A user can create, change, save, reload and run a scenario in the browser, using existing modules, without writing code. An invalid scenario shows why it is refused.

## AC-16 — Issued Money

Money grows and shrinks only through an institution the manifest authorizes, and the total always equals what it has issued minus what it has destroyed. Any other change is refused.

## AC-17 — Adjusting Prices

Prices and wages rise in a shortage and fall in a surplus, without anyone editing the manifest during the run.

## AC-18 — Population

Over 50 years, the population changes only through births, deaths and migration. The numbers of births and deaths agree with the rates in the manifest, within the range expected by chance. Nothing the dead held is lost.

## AC-19 — Business Lifecycle

Businesses are founded, grow, shrink and close during a run, and what they held always passes to someone. Once debts exist, they can go bankrupt.

## AC-20 — Decades

A 50-year run completes within the target in 19.1, with memory that does not grow with the length of the run.

---

# 22. Implementation Roadmap

The implementation should validate architectural assumptions progressively rather than attempting to build the complete framework immediately.

## Phase 0 — Formal Foundation

**Objective:** Define the kernel contracts before implementation.

Deliverables:

- Entity model.
- Resource model.
- Economic event model.
- Transaction lifecycle.
- Financial accounting model.
- Simulation calendar.
- Model Manifest schema.
- Module interface specification.

Exit criterion: The team can describe a complete economic transaction and resource transformation without relying on implementation-specific assumptions.

## Phase 1 — Minimal Economic Kernel

**Objective:** Prove that the kernel can execute a coherent economy.

Implement:

- Entity management and typed schemas.
- Resource tracking.
- Economic events.
- Transaction validation and commitment.
- Model Manifest and module compatibility validation.
- One behavior, one production and two allocation mechanisms (posted-price and administrative), behind the Phase 0 module interfaces.
- Financial accounting, as the first optional module.
- Deterministic scheduler.
- Basic PRNG.
- Simple checkpointing.

Build a minimal scenario:

- Households.
- One producer.
- One good.
- Labor.
- Production.
- Consumption.
- Transfers.

Exit criterion: The scenario runs deterministically on the same kernel both with money and without it (AC-13), passing physical checks in both cases and financial checks in the first.

## Phase 2 — Economic Mechanism Interfaces

**Objective:** Prove that the framework can support different economic models.

Implement:

- Additional agent behaviors.
- Additional production functions.
- Additional allocation mechanisms.
- Basic declarative rules.
- The mechanisms of growth: issued money, adjusting prices, population and business lifecycle.

Build in this order:

1. Money issued by institutions (6.2). It comes first because a growing population with a fixed amount of money runs short of it.
2. Adjusting prices and wages (9.2).
3. Population, with processes that can run monthly or yearly (7.5, 12.1).
4. Business lifecycle, without debts (8.5). Owners are simple links; full property rights wait for Phase 3.
5. Long runs: event history, ended entities and the benchmark in 19.1.
6. Saving and loading manifests as files.
7. A simple scenario editor in the browser: choose modules and parameters, set entity types, resources and starting conditions, see why a manifest is refused, run it, and view basic results.

The visual rule builder, institution editor and experiment manager stay in Phases 4 and 5.

Exit criterion: Two materially different economic configurations, each saved as a file, run through the same kernel without modifying core engine code. A user can open either one in the editor, change it and run it without writing code. One of them runs for 50 years with a changing population, businesses, prices and money supply.

## Phase 3 — Financial and Institutional Systems

**Objective:** Introduce more sophisticated economic structures.

Implement:

- Ownership and property rights (required for collateral).
- Advanced market mechanisms.
- Banking.
- Deposit creation.
- Loans.
- Interest.
- Insolvency, including the bankruptcy of businesses.
- Debt resolution.
- Taxation.
- Subsidies.
- Institutional function interfaces.

Brought forward from Phase 5 (user, 2026-12-18), so that behaviours can be tested and published models docked before the financial system is built:

- Paired-seed experiments, parameter sweeps and statistical analysis (an experiment runner).
- Pattern measurement across many seeds.
- Docking published models: Gode and Sunder (1993) first, then Lengnick (2013), each against success criteria registered before any code.

Exit criterion: A multi-agent economy with financial institutions completes a multi-period simulation without accounting inconsistencies.

## Phase 4 — Reprogrammability and Spatial Economics

**Objective:** Make the framework accessible to users building custom economic systems.

Implement:

- Visual rule builder.
- Fuzzy logic.
- Advanced rule conflict resolution.
- Housing: construction, rent, sales and changing prices.
- Spatial zones and city growth.
- Migration.
- External economy.
- Regional metrics.

Exit criterion: A user can create a custom housing or institutional scenario without modifying engine code. One such scenario simulates a city's growth and housing prices over 50 years.

## Phase 5 — Scientific Experimentation and Scaling

**Objective:** Turn EconLab into a practical experimentation environment.

Implement:

- Paired-seed experiments, parameter sweeps and statistical analysis: first versions brought forward to Phase 3; Phase 5 extends them.
- Rule ablation.
- Historical data and calibration: fitting a model to a real place's past, then testing it against years it was not fitted to.
- Event tracing.
- Advanced checkpointing.
- Remote persistence.
- Performance profiling.
- Engine optimization.

Exit criterion: Users can execute, compare, reproduce and inspect experiments with documented performance and reproducibility guarantees.

---

# 23. Architectural Decisions That Must Be Resolved Before Full Development

These decisions must be addressed during Phase 0. They should not be hidden inside implementation choices.

1. **State representation:** How are entity properties, relationships, resources and financial accounts stored and indexed?

2. **Transaction isolation:** How are multiple proposed operations validated against shared resources and constraints?

3. **Event semantics:** Resolved in 5.1. Still open: how duplicate and cascading commands are limited.

4. **Time semantics:** How are different frequencies aligned when daily, monthly and annual processes interact?

5. **Module lifecycle:** How are module initialization, execution, failure and checkpoint restoration handled?

6. **Numeric model:** Which numeric types are used for quantities, money, prices and ratios? Where is fixed-point arithmetic necessary?

7. **Reproducibility:** Which execution environments receive bit-exact guarantees, and which receive statistical or semantic equivalence guarantees?

8. **Checkpoint compatibility:** How are old simulations loaded when module or schema versions change?

9. **Agent information:** How are information views generated, updated and made available to behavioral models?

10. **Experiment isolation:** How are random streams coupled across intervention scenarios when their execution paths diverge?

---

# 24. Final Product Definition

EconLab should be built around a small, reliable and extensible economic kernel.

The first version should not attempt to simulate every economic system.

It should prove something more important:

**That fundamentally different economic mechanisms can be implemented through common, well-defined interfaces without changing the engine's core.**

The initial success criterion is not the number of agents, the complexity of the visual rule builder or the number of economic theories supported.

It is architectural flexibility demonstrated by working simulations.

The premise is first tested at the end of Phase 2, with items 1 and 2 below. It is fully validated when EconLab can run:

1. A simple market economy.
2. A centrally allocated economy.
3. A cooperative economy.
4. A closed housing economy with a public housing bank.

using the same kernel, different model manifests and interchangeable mechanisms.

Premade configurations, such as free-market capitalism, will be delivered later as manifests and modules. They must require no kernel changes.

That should be the foundation on which the rest of EconLab is built.