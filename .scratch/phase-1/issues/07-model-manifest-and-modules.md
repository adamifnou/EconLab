# 07: Model Manifest and modules

**Status:** resolved
**Level:** Critical
**Blocked by:** 06
**SRS:** 2.2, 3.2, 12.2, 15.1, 15.2, 15.3, 17.1, FR-12, AC-11, AC-13
**ADRs:** 0001, 0002, 0003, 0004
**Test seams:**

1. The public interface of `econlab-model`, called natively from `crates/model/tests/`, with invented modules.
2. The public interface of `econlab-kernel`, from `crates/kernel/tests/`, for `Property::check_value`.

**Test command:** `cargo test`

## Goal

A whole simulation can be described by one Model Manifest: plain data saying which economic modules run, with which settings, on what starting world. Starting it either gives a running simulation or refuses, saying why.

## The idea

- A **module** is Rust code for one piece of economics, such as a way to produce goods.
- The **catalogue** is the list of modules this build of EconLab contains.
- The **manifest** picks modules from the catalogue and sets their parameters.

Swapping one production module for another then means editing the manifest, not the engine.

## Scope

### 1. New package

- `crates/model` (`econlab-model`) depends only on `econlab-kernel`. It is SRS 3.1's Layer 2.
- It is separate because the manifest must name economic categories such as "finance", which the kernel must not know (SRS 3.2). The existing dependency check keeps them apart.

### 2. Modules

- A module declares an id, a version, the categories it belongs to (possibly none), the interfaces it provides and requires, the modules it conflicts with, its parameters and an `install` function.
- An interface is a name and a whole-number version. Here it is only a label to match. How one module uses another is the next tickets' work.
- A parameter has a name, value type, optional default and optional unit. With no default, the manifest must set it. With a null default, it may be null.
- `install` can read its parameters, change the world at tick 0, draw setup random numbers and add processes. It must check that any entity type, resource or property its parameters name exists.
- The kernel sees each process as `<module id>/<process name>`, and each setup random stream as `<module id>/<stream>`, so modules cannot clash. Ids must not contain `/`; this is documented, not checked.

### 3. Manifest

It lists, all as plain data:

- the model's name and version, and the engine version;
- the modules in order, each with its exact version and any parameters;
- the categories left absent;
- entity types, resources and initial entities;
- the calendar, phases and seed.

Initial entities are groups: a type, how many, their property values and the stock each one holds. Entities that differ randomly or refer to each other are created by a module instead.

### 4. Starting

In this order, stopping at the first refusal:

1. Check the model's name and the engine version.
2. Check each module, in manifest order:
   - it is in the catalogue, at exactly the version asked for, and listed once;
   - every interface it requires, at that version, is provided by a module listed **before** it. This also rules out circular dependencies;
   - its parameters are known, given once, all set, and valid.
3. Check that no two listed modules conflict. One of the two declaring it is enough.
4. Check that every category is either used by a listed module or declared absent, and not both.
5. Register the manifest's entity types, then its resources.
6. Create the initial entities, make them active and add their stock, in one transaction of kind `"setup"` at tick 0. If there are none, no event is recorded. A group with a count of 0 is still checked, as if it had one entity.
7. Install the modules in manifest order.
8. Call `Simulation::start`.

Processes in the same phase therefore run in manifest order.

Afterwards the running model gives back its manifest with every parameter's actual value, defaults included and in the order the module declares them, so no assumption is hidden (SRS 2.2). Starting again from that manifest gives an identical run.

### 5. Standard phases

`standard_phases()` gives this list, which a manifest can use or replace. A manifest stores the phases themselves, so a later change to the list cannot alter an existing model.

`demographics`, `policy`, `information`, `planning`, `production`, `allocation`, `settlement`, `insolvency`

They are steps 2 to 9 of SRS 12.2. The kernel itself does step 1 (advancing time) and step 10 (closing the tick). Step 11 (metrics and checkpoints) happens between ticks.

## Interface

All types are public. Plain-data types derive `Debug, Clone, PartialEq`. `ManifestError` implements `std::error::Error` with messages that say why.

```rust
// econlab_model

pub struct Manifest {
    pub name: String,
    pub version: u32,                          // of this model
    pub engine: String,                        // must equal econlab_kernel::engine_version()
    pub modules: Vec<ModuleUse>,
    pub absent: Vec<Category>,
    pub entity_types: Vec<EntityType>,
    pub resources: Vec<Resource>,
    pub initial: Vec<EntityGroup>,
    pub calendar: Calendar,
    pub phases: Vec<String>,
    pub seed: u64,
}

pub struct ModuleUse {
    pub id: String,
    pub version: u32,
    pub parameters: Vec<(String, Value)>,
}

pub struct EntityGroup {
    pub entity_type: String,
    pub count: u32,
    pub values: Vec<(String, Value)>,
    pub stocks: Vec<(String, i64)>,            // resource, amount held by each entity
}

pub enum Category {                            // also Copy, Eq; SRS 15.1
    Behavior, Information, Demographics, Production, Allocation,
    Finance, Ownership, Institutions, ExternalSector,
}

#[derive(Clone)]
pub struct Module {
    pub id: String,
    pub version: u32,
    pub categories: Vec<Category>,
    pub provides: Vec<Interface>,
    pub requires: Vec<Interface>,
    pub conflicts: Vec<String>,                // module ids
    pub parameters: Vec<Parameter>,
    pub install: fn(&mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>>,
}

pub struct Interface { pub name: String, pub version: u32 }

pub struct Parameter {
    pub name: String,
    pub value_type: ValueType,
    pub default: Option<Value>,                // None: must be set; Some(Null): may be null
    pub unit: Option<String>,
}

pub struct Setup<'a>;                          // what a module sees while installing

impl Setup<'_> {
    pub fn parameter(&self, name: &str) -> Option<&Value>;   // None if the module declares no such parameter
    pub fn world(&mut self) -> &mut World;
    pub fn random(&self, stream: &str) -> Random;
    pub fn add_process(&mut self, process: Process);
}

pub struct Model;                              // Deref + DerefMut<Target = Simulation>

impl Model {
    pub fn start(manifest: Manifest, catalogue: &[Module]) -> Result<Model, ManifestError>;
    pub fn manifest(&self) -> &Manifest;       // every parameter filled in
}

pub fn standard_phases() -> Vec<String>;

pub enum ManifestError {
    EmptyName,
    WrongEngine { wanted: String, running: String },
    UnknownModule(String),
    WrongModuleVersion { module: String, wanted: u32, available: u32 },
    DuplicateModule(String),
    MissingInterface { module: String, interface: Interface },   // not provided by an earlier module
    UnknownParameter { module: String, parameter: String },
    DuplicateParameter { module: String, parameter: String },
    MissingParameter { module: String, parameter: String },
    InvalidParameter { module: String, parameter: String, reason: ValueError },
    Conflict { module: String, with: String },                   // in manifest order
    UndeclaredCategory(Category),              // neither used nor absent
    UsedCategory { category: Category, module: String },         // declared absent but used
    Registration(RegistrationError),
    Initial(TransactionError),
    Install { module: String, reason: String },
    Schedule(ScheduleError),
}

// Added to econlab_kernel: the check it already makes, made public.
impl Property {
    /// Checks type, null and constraints. A reference other than null is refused.
    pub fn check_value(&self, value: &Value) -> Result<(), ValueError>;
}
```

## Design limits

- No third-party libraries (ADR 0001).
- No threads, clocks or unordered maps (ADR 0002).
- Nothing in `econlab-model` runs during a tick, so it adds no cost per tick.
- `econlab-model` contains no economic mechanism. Categories and phases are labels it does not act on, beyond Scope 4's checks.
- The kernel's only change is `Property::check_value`.

## How this meets SRS 15.2

| A module must declare | Here |
|---|---|
| Id, version, dependencies, provided interfaces, configuration schema, default parameters | fields of `Module` |
| Required kernel capabilities | not needed: the module and kernel are compiled together, and the manifest fixes the engine version |
| Determinism | not needed: ADR 0002 requires it of every module |
| State serialization | not needed yet: modules keep no state of their own, everything is in the world |
| Checkpoint compatibility | exact versions only, until the checkpoint ticket |

## Out of scope

- Saving the manifest to a file and reading it back, and the rest of SRS 15.1's "exportable". This goes with the checkpoint ticket, since both need one file format.
- Real economic modules, and how modules use each other's interfaces.
- Module-owned state and invariants, which go with the accounting ticket, their first user.
- The same module used twice in one manifest, version ranges, version migration (SRS 15.4), rules, undoing a failed start, browser bindings and benchmarks.

## Acceptance criteria

- [x] A manifest with two invented modules starts and runs, and its modules' processes act on the world at the right ticks.
- [x] Replacing one module with another that provides the same interface, by changing only the manifest, starts and gives different results.
- [x] A manifest with no modules and every category absent starts and steps (AC-13).
- [x] Each `ManifestError` is returned for its cause, with a message saying why.
- [x] A required interface is refused if it is missing, has another version, or comes from a module listed later.
- [x] A conflict is refused whichever of the two modules declares it.
- [x] Parameters given, defaulted and null reach `install` correctly, and every value type but references can be used.
- [x] Initial entities are active, with the right number, values and stock, in one `"setup"` event at tick 0. With none, there is no event.
- [x] Two modules with a process of the same name both run, and draw different numbers from a setup stream of the same name.
- [x] Processes in one phase run in manifest order.
- [x] The model gives back its manifest with defaults filled in, and starting from that gives identical stocks, flows and events.
- [x] `standard_phases()` matches Scope 5.
- [x] `Property::check_value` agrees with the checks made when an entity is created.
- [x] `npm run check:kernel-deps` was seen to fail with `econlab-model` added as a kernel dependency, afterwards undone.
- [x] All of tickets 02 to 06's behaviours still hold.
- [x] `npm run check` passes.

## Progress

- [x] Package scaffolded; `npm run check:kernel-deps` seen to fail with `econlab-model` as a normal and as a dev dependency, then undone
- [x] `Property::check_value`
- [x] A manifest with no modules starts and steps
- [x] The model's name and engine version are checked
- [x] Entity types, resources and initial entities are set up
- [x] Modules install and run, with their own process and stream names
- [x] Module parameters are checked, filled in and given back
- [x] Module versions and interfaces are checked
- [x] Conflicts, categories and the standard phases
- [x] Whole models run, swap modules and repeat (already worked)
- [x] Review findings resolved
- [x] Review and verification passed
- [x] Follow-up: an empty initial group (count 0) is checked as if it had one entity
