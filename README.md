# EconLab

EconLab is a reprogrammable economics simulation framework. Its kernel knows nothing about any particular economy. Economic mechanisms (markets, production, money, population, rules) are separate modules. A model is a manifest that picks and configures modules. An experiment is a JSON file that runs a model with seeds and records what happens.

The aim is that users can build different economic systems (market, planned, barter, or mixed) from explicit, interchangeable parts, and see every assumption behind a simulation.

The kernel guarantees consistency. The model defines the economy.

## Design principles

- **Whole-number money.** Amounts that must balance are `i64` values with checked arithmetic. Floats are used only in derived statistics.
- **Deterministic randomness.** Random numbers come from seeded SipHash streams, so a seed and a manifest give the same run. Results are bit-identical per environment (native Rust on Apple Silicon, and WebAssembly in a pinned Chromium), and the native build also on Linux x86_64 for the runs covered by a committed fingerprint.
- **Kernel independence.** The kernel never depends on a specific economic mechanism.
- **Emergence, not imposition.** Agents differ through their own properties, and patterns should arise from the rules rather than being written into the code.
- **Assumptions are visible.** Every mechanism is declared in the manifest. Nothing is introduced silently.

Design decisions are recorded as short records in `docs/adr/`.

## How EconLab works

### Packages

The Rust workspace has six crates. Arrows point from a crate to the crates it depends on (its `Cargo.toml`). The kernel depends on no other crate, so no economic mechanism can leak into it. The UI and the docking tools sit outside Cargo: the UI loads the WebAssembly build of `wasm`, and the docking tools run the experiment binary.

```mermaid
flowchart TD
    subgraph rust["Rust workspace (crates/)"]
        kernel["kernel<br/>econlab-kernel"]
        model["model<br/>econlab-model"]
        mechanisms["mechanisms<br/>econlab-mechanisms"]
        experiment["experiment<br/>econlab-experiment"]
        bench["bench<br/>econlab-bench"]
        wasm["wasm<br/>econlab-wasm"]
    end
    ui["ui/<br/>browser editor (TypeScript)"]
    docking["tools/docking/<br/>docking scripts (TypeScript)"]

    model --> kernel
    mechanisms --> kernel
    mechanisms --> model
    experiment --> kernel
    experiment --> mechanisms
    experiment --> model
    bench --> kernel
    bench --> mechanisms
    bench --> model
    wasm --> kernel
    wasm --> model
    wasm --> mechanisms
    ui -.->|"imports the wasm build"| wasm
    docking -.->|"runs the binary"| experiment
```

The kernel is generic: it knows about entities, resources, transactions and ticks, but not about markets or money. `model` turns a manifest into a running simulation, and `mechanisms` supplies the economic modules that a manifest can choose from.

### Kernel core

The kernel holds a `World` of typed entities and resources. Every change to the world happens inside a `Transaction`, which is either committed as a recorded `Event` or rolled back. A `Simulation` runs the world tick by tick, calling each scheduled `Process` in its phase order.

```mermaid
classDiagram
    direction LR
    class World {
        +register_type(EntityType)
        +register_resource(Resource)
        +add_invariant(Invariant)
        +begin(TransactionInfo) Transaction
    }
    class EntityType {
        +String name
        +u32 version
    }
    class Property {
        +String name
        +bool mutable
    }
    class Resource {
        +String name
        +String unit
    }
    class Invariant {
        +String name
    }
    class Transaction {
        +create_entity()
        +set_property()
        +transfer()
        +commit() EventId
    }
    class Event {
        +EventId id
        +changes
    }
    class Simulation {
        +step() u64
        +snapshot() Snapshot
        +take_events() Vec~Event~
    }
    class Schedule {
        +phases
        +processes
    }
    class Process {
        +String name
        +String phase
        +String every
    }
    class Tick {
        +number() u64
        +random(stream) Random
        +begin(kind) Transaction
    }
    class Random {
        +between(min, max)
    }

    Simulation "1" *-- "1" World
    Simulation ..> Schedule : started from
    Schedule "1" *-- "0..*" Process
    Process ..> Tick : run with
    Tick ..> Random : draws from
    Tick ..> Transaction : opens
    World "1" *-- "0..*" EntityType : registers
    EntityType "1" *-- "0..*" Property : has
    World "1" *-- "0..*" Resource : registers
    World "1" *-- "0..*" Invariant : checked at commit
    Transaction --> World : borrows
    World "1" *-- "0..*" Event : records
```

Each commit is recorded as a permanent event listing its changes, so the history of a run can be audited. `Snapshot` saves the state between two ticks, and `Simulation::restore` brings it back.

### Model and experiment

A `Manifest` lists the modules to use, the entity types, resources and starting entities, the calendar, the phases and the seed. `Model::start` checks the manifest against the module catalogue, lets each module install its processes and invariants into the world, and returns a running model. An `Experiment` file holds one manifest plus scenarios (named sets of parameter overrides), sweeps (one parameter tried over a list of values, each value becoming a scenario), seeds and metrics. `Experiment::manifest_for` gives the manifest for one scenario and seed.

```mermaid
classDiagram
    direction LR
    class Manifest {
        +String name
        +u32 version
        +u64 seed
        +phases
        +modules
        +initial
    }
    class ModuleUse {
        +String id
        +u32 version
        +parameters
    }
    class EntityGroup {
        +String entity_type
        +u32 count
        +values
        +stocks
    }
    class Module {
        +String id
        +u32 version
        +parameters
        +install(Setup)
    }
    class Setup {
        +world() World
        +add_process(Process)
        +add_invariant(Invariant)
    }
    class Model {
        +start(Manifest, catalogue) Model
        +step_days(u32)
    }
    class Simulation
    class Experiment {
        +Manifest manifest
        +u64 days
        +u64 every
        +String baseline
        +from_text(text, manifest, catalogue)
        +manifest_for(scenario, seed) Manifest
    }
    class Scenario {
        +String name
        +overrides
    }
    class Override {
        +String module
        +String parameter
        +Value value
    }
    class Sweep {
        +String name
        +String module
        +String parameter
        +values
    }
    class Metric {
        +String name
        +kind() Kind
    }

    Manifest "1" *-- "0..*" ModuleUse : uses
    Manifest "1" *-- "0..*" EntityGroup : starts with
    ModuleUse ..> Module : id names
    Module ..> Setup : installs with
    Model "1" *-- "1" Manifest : keeps
    Model "1" *-- "1" Simulation : runs
    Model ..> Module : started from catalogue
    Experiment "1" *-- "1" Manifest : base
    Experiment "1" *-- "0..*" Metric : records
    Experiment "1" *-- "0..*" Scenario : runs
    Sweep ..> Scenario : expands to one per value
    Scenario "1" *-- "0..*" Override : sets
    Override ..> Module : names
    Experiment ..> Manifest : manifest_for
    Manifest ..> Model : Model::start
```

The module catalogue itself is `econlab_mechanisms::catalogue()`, which returns the `Module` values the model code checks manifests against.

### One experiment run

The `econlab-experiment` binary reads the experiment file and its manifest, parses them, and then runs every scenario under every seed. Each run starts a fresh model, steps it day by day, and records metrics and events. Each day's changes happen inside transactions, so a failed change leaves the world unchanged.

```mermaid
sequenceDiagram
    actor User
    participant CLI as experiment main.rs
    participant Exp as Experiment
    participant Run as run.rs
    participant Model
    participant Sim as Simulation
    participant Tx as Transaction

    User->>CLI: econlab-experiment experiment.json
    CLI->>Exp: from_text(experiment, manifest, catalogue)
    CLI->>Run: run(experiment, catalogue)
    loop each scenario and seed
        Run->>Exp: manifest_for(scenario, seed)
        Exp-->>Run: Manifest
        Run->>Model: Model::start(manifest, catalogue)
        loop each day
            Run->>Sim: step()
            loop each process due this tick
                Sim->>Tx: Tick begin, then changes are staged
                Tx-->>Sim: commit, or drop to roll back
            end
            Sim->>Sim: close tick, expire and check stocks
            Run->>Sim: take_events()
            Run->>Run: record metrics and event rows
        end
    end
    Run-->>CLI: JSON output
    CLI-->>User: printed JSON
```

Metrics are written every `every` days, as set in the experiment file. The output is one JSON document with the rows, the event records and the metadata of the run.

### Transaction lifecycle

A transaction is open while changes are staged. Its commit checks the invariants, and only then is an event recorded. If it is refused or dropped before a successful commit, every staged change is undone, newest first.

```mermaid
stateDiagram-v2
    [*] --> Open: World begin checks the info
    Open --> Staged: change staged
    Staged --> Staged: more changes
    Open --> Refused: an operation is refused
    Staged --> Refused: an operation is refused
    Open --> RolledBack: dropped without commit
    Staged --> RolledBack: dropped without commit
    Staged --> Checking: commit
    Open --> RolledBack: commit with no changes
    Refused --> RolledBack: commit returns the refusal
    Checking --> Committed: all invariants pass
    Checking --> RolledBack: an invariant fails
    Committed --> [*]: event recorded
    RolledBack --> [*]: changes undone
```

## Docking: checking EconLab against published models

Docking means reproducing the results of a published model in EconLab, and recording every place where the reproduction departs from the paper. Each docking has a pre-registered protocol, so the tests are fixed before results are seen, and every deviation is logged.

### Gode and Sunder (1993): done

- **Paper:** Gode, D. K., Sunder, S. (1993). "Allocative efficiency of markets with zero-intelligence traders: market as a partial substitute for individual rationality." *Journal of Political Economy* 101(1), 119–137.
- **Reproduced:** double-auction markets with zero-intelligence traders, in two forms: ZI-C (budget-constrained) and ZI-U (unconstrained), across the paper's five markets, with allocative efficiency, price dispersion and profit dispersion.
- **Key result:** ZI-C markets reach about 97 to 100% efficiency and ZI-U markets much less (about 49 to 90%, depending on the market). The ZI-U row of the paper's Table 2 matches in all five markets, though in markets 3 to 5 this holds by construction from the digitised schedules, so only markets 1 and 2 are independent evidence.
- **Verification:** the engine matches an independent clean-room reference written from the protocol. Relational tests (ZI-C against ZI-U, on efficiency, price error and dispersion) and distributional tests pass in all five markets. Against the published ZI-C values, markets 1, 3 and 5 fall inside the 99.9% predictive interval and markets 2 and 4 fall just outside it, with the paper's value slightly lower than the engine's.
- **Main deviations:** the market schedules were digitised from the paper's graphs, good to about one price unit, so the integers were chosen by stated rules. Periods keep the zero-surplus trades that sit at the equilibrium price; the paper's trade counts suggest its 30-second periods may have cut these, which is not tested. The Table 1 slopes were fitted over 2,000 periods rather than 6, so they are not directly comparable.
- **Status:** done. Pre-registered protocol, results and the full deviations log are in the links below.
- **Links:** protocol `docs/docking/gode-sunder-1993.md`; results `docs/docking/gode-sunder-1993-results.md`; engine inputs `docs/docking/gode-sunder-1993/README.md`.

### Lengnick (2013): in progress

- **Paper:** Lengnick, M. (2013). "Agent-based macroeconomics: A baseline model." *Journal of Economic Behavior & Organization* 86, 102–120.
- **Reproduced so far:** the model is transcribed into a pre-registered protocol (approved and frozen), and the engine inputs are generated for the paper-size initial conditions IC-1 and IC-2, with one experiment file for each of the protocol's labels except `p7c`.
- **Pattern run L (done):** 100 seeds, 600 months, on initial condition IC-1. Pre-registered pattern verdicts: price dispersion and price steps observed; inequality (wealth more unequal than income) observed; firm-size skew observed; booms and busts not observed. Pattern 5 (exit hazard) waits for run V.
- **Not done:** the paper's full comparison of results and the remaining experiments (P1 to P8 sweeps, including `p7c`, which needs checkpoint branching). The `fingerprint` check guards the engine's behaviour on long runs.
- **Deviations (logged):** the paper's random draws for the initial network are replaced by fixed keyed draws; daily demand is rounded to whole goods; the paper's consumption phase is absent; the order of daily phases is set by the manifest; a firm's search weight lags its size by one step within a month.
- **Status:** in progress.
- **Links:** protocol `docs/docking/lengnick-2013.md`; engine inputs and deviations `docs/docking/lengnick-2013/README.md`; pattern report `docs/patterns/report-L.md` (with pre-registration `docs/patterns/pre-registration.md`).

### What is next

`docs/docking/candidates.md` ranks about fifteen further papers by difficulty, including Wright (2005), Cliff (1997) and Gintis (2007) as the easier next steps. Papers are not redistributed in the repository (see `docs/docking/sources/README.md`).

## Repository layout

- `crates/kernel/`: the economy-agnostic engine: time, agents, properties, the event loop and seeded randomness. It has no economic logic.
- `crates/mechanisms/`: economic modules (markets, allocation, production, money, population, business lifecycle, rules).
- `crates/model/`: the manifest format: reading, checking and saving models as files.
- `crates/experiment/`: the command-line runner for experiment files, plus the pattern analysis.
- `crates/bench/`: benchmarks and the long-run scenarios used for performance and the Phase 2 checks.
- `crates/wasm/`: the WebAssembly build used by the browser editor.
- `ui/`: the browser editor and viewer (Svelte, Vite, TypeScript).
- `tools/docking/`: the docking reference implementations, statistics, comparisons and fingerprint scripts (TypeScript).
- `docs/`: the decision records (`adr/`), docking protocols and results (`docking/`), pattern reports (`patterns/`), model descriptions (`models/`), benchmarks, research notes, and `creating-worlds.md`.
- `examples/`: ready-to-run manifests (village economies).
- `worlds/`: further example worlds.
- `tests/`: browser tests (Playwright).
- `.scratch/`: work tickets and specifications, one per file, kept in the repository as the issue tracker.

## Getting started

**Prerequisites**

- Rust, pinned to 1.100.1 by `rust-toolchain.toml`. The file also adds the `wasm32-unknown-unknown` target. Install with `rustup`.
- Node 26 (CI uses 26.15.0) and npm, for the UI, the docking tools and the browser tests.
- `wasm-pack`, for the browser build.

**Install dependencies**

```sh
npm install
```

**Run the Rust tests**

```sh
cargo test
```

**Run the full check**, which CI runs on every push:

```sh
npm run check
```

This covers formatting, clippy, the Rust tests, the kernel dependency check, the WebAssembly build, the UI checks and tests, the docking tests and checks, and the browser tests.

**Run an experiment**

The experiment runner reads an experiment file (a model plus seeds and outputs) and writes its results:

```sh
cargo run --release -q -p econlab-experiment -- <experiment.json>
```

The runner's behaviour is covered by `crates/experiment/tests/cli.rs`. Examples of experiment files are in `docs/docking/gode-sunder-1993/` and `docs/docking/lengnick-2013/experiments/`.

**Fingerprint checks**

Some long runs have a committed fingerprint, a SHA-256 of their recorded output, so a change in engine behaviour shows up.

- `npm run check:lengnick` runs 120 months and is part of `npm run check`.
- `npm run check:fingerprint` runs 7,000 months (about 18 minutes). It runs in its own CI job and gates every merge that touches `crates/`.
- After an intended change, the fingerprint is updated with `tools/docking/lengnick/fingerprint.ts` and committed with the reason.

**Create your own world**

See `docs/creating-worlds.md`. It starts from a ready-made village and shows how to change a value, in Rust or in a manifest file.

## Status and roadmap

Phase 2 (issued money, adjusting prices and wages, population, business lifecycle, long runs, saved manifests, and the browser editor) is assessed in `docs/phase-2-exit.md`, with each claim linked to its test. Some claims there are only partly met, and the document says which. Phase 3 (accounting, credit and insolvency) is planned in `.scratch/phase-3/`.
