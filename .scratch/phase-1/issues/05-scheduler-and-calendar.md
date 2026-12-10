# 05: Scheduler and calendar

**Status:** resolved
**Level:** Critical
**Blocked by:** 04
**SRS:** 2.4, 3.2, 4.6, 5.1, 12.1, 12.2, 12.3, 16.2, 19.2, FR-07, AC-05
**ADRs:** 0001, 0002
**Test seams:**

1. The public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`.
2. `Simulation::step`, from a unit test inside the kernel that corrupts a stored amount. The public interface cannot produce a stock mismatch, so seam 1 cannot show the step failing on one.

**Test command:** `cargo test`

## Goal

A model can declare its own time units, an ordered list of phases and the processes that run in them. The kernel then advances the world one tick at a time, in the same order every time.

## Scope

### 1. Calendar

- A model names the length of one tick, such as "day", and any longer periods as a whole number of ticks, such as "month" = 30.
- Periods need not fit inside each other: a 7-tick week and a 30-tick month can both be used. Each one counts from tick 0.
- Lengths are fixed. Real calendar dates and months of differing lengths are out of scope.

### 2. Phases and processes

- A model lists its phases in order. Their names mean nothing to the kernel.
- A process is a named function that belongs to one phase and runs every tick or once per period.
- It is due on each tick where `tick % length == offset`. With a 30-tick month, offset 0 is the last day (30, 60, ...) and offset 1 the first (1, 31, ...).
- Each tick runs the phases in order and, inside a phase, the due processes in the order they were listed. A phase with nothing due is skipped.
- A process can read the world and begin transactions, always at the current tick. It cannot register types or resources, or take events.
- The events a process can read are those committed so far in the current tick, so results never depend on when the host takes events. (Added in review.) `take_events` still returns every untaken event.
- A process keeps no state of its own, because a checkpoint could not save it. What it needs to remember goes into the world.

### 3. Starting

- The model sets up a `World`, with any starting entities and stock in transactions at tick 0, and hands it to a `Simulation`. From then on, only processes can change it.
- Starting is refused, with an error saying why, for:
  - an empty or duplicate unit, period, phase or process name (a period cannot share the unit's name);
  - a period of zero ticks;
  - a process with an unknown phase or period, or an offset not below its period's length;
  - a world with a transaction after tick 0.
- Starting then closes tick 0, as below.

### 4. Stepping and closing a tick

- `step` advances time by one tick, runs the phases and closes the tick.
- Closing a tick first expires all non-storable stock, in one transaction of kind `"expire"` with no source, causes or related entities. If there is none, no event is recorded. It then runs `check_stocks`.
- A tick in which nothing happens is valid.

### 5. Failure

- A refused transaction is ordinary: the process sees the refusal and decides what to do.
- If a process returns an error, the step stops at once. Later processes do not run and the tick is not closed. Transactions already committed stay, and an open one rolls back. The error names the tick, phase, process and reason.
- If `check_stocks` fails, the step returns the mismatch.
- After either failure the simulation is stopped: every later `step` returns the same error and runs nothing. The world can still be read and `tick` is still the last completed tick.

## Interface

All types are public in `econlab_kernel`. Error types derive `Debug, Clone, PartialEq` and implement `std::error::Error` with messages that say why. `Calendar` and `Period` derive `Debug, Clone, PartialEq`.

```rust
pub struct Calendar {
    pub unit: String,              // the length of one tick
    pub periods: Vec<Period>,
}

pub struct Period { pub name: String, pub ticks: u64 }

pub struct Process {
    pub name: String,
    pub phase: String,
    pub every: String,             // the calendar's unit, or one of its periods
    pub offset: u64,               // 0 when `every` is the unit
    pub run: Box<dyn Fn(&mut Tick<'_>) -> Result<(), Box<dyn std::error::Error>>>,
}

pub struct Schedule {
    pub calendar: Calendar,
    pub phases: Vec<String>,
    pub processes: Vec<Process>,
}

pub struct Simulation;             // owns its World

impl Simulation {
    pub fn start(world: World, schedule: Schedule) -> Result<Simulation, ScheduleError>;
    pub fn step(&mut self) -> Result<u64, StepError>;   // the tick just completed
    pub fn tick(&self) -> u64;                          // the last completed tick; 0 after start
    pub fn world(&self) -> &World;
    pub fn take_events(&mut self) -> Vec<Event>;
}

pub struct Tick<'a>;               // Deref<Target = World> for reading

impl Tick<'_> {
    pub fn number(&self) -> u64;
    pub fn begin(
        &mut self,
        kind: &str,
        source: Option<EntityId>,
        related: &[EntityId],
        causes: &[EventId],
    ) -> Result<Transaction<'_>, TransactionError>;
}

pub enum ScheduleError {
    EmptyUnit,
    EmptyPeriodName,
    DuplicatePeriod(String),       // including one named like the unit
    ZeroLength(String),            // the period
    EmptyPhaseName,
    DuplicatePhase(String),
    EmptyProcessName,
    DuplicateProcess(String),
    UnknownPhase { process: String, phase: String },
    UnknownPeriod { process: String, period: String },
    OffsetTooLarge { process: String, offset: u64, length: u64 },
    AlreadyRan { last: u64 },      // the world's last committed tick
    Stocks(StockMismatch),         // closing tick 0
}

pub enum StepError {
    Process { tick: u64, phase: String, process: String, reason: String },
    Stocks { tick: u64, mismatch: StockMismatch },
}
```

## Design limits

- No third-party libraries (ADR 0001).
- No threads, clocks or unordered maps (ADR 0002).
- The scheduler's own cost per tick depends on the number of processes, not entities. Expiring and `check_stocks` may search stocks.
- The kernel gives no phase, process or period special treatment (SRS 3.2). The default phase list in SRS 12.2 has economic names, so it belongs to the Model Manifest ticket.

## How this meets SRS 12.3

Processes run only when the schedule says so, at most once per tick, and nothing reacts to events. Events therefore cannot cascade and a command cannot be released twice, so no limit is needed yet.

## Out of scope

Commands scheduled for a future tick, the default phase sequence, the Model Manifest, module descriptors, module-owned state and invariants, random numbers, checkpoints, metrics, play and pause controls, real dates, undoing a failed tick, browser bindings and benchmarks.

## Acceptance criteria

- [x] Phases run in declared order and processes in listed order within a phase, whatever order the phases' processes were listed in.
- [x] Daily, weekly and monthly processes run on exactly the right ticks over at least two months, including with offsets.
- [x] A process reads what earlier processes committed in the same tick, and its events carry the current tick.
- [x] Each bad schedule, and a world that has already run, returns the right error.
- [x] Non-storable stock left at setup or in any tick expires as that tick closes, storable stock does not, and the next tick runs. A tick with none records no expiry.
- [x] A refused or uncommitted transaction in a process changes nothing and does not stop the run.
- [x] A process error stops the step, keeps earlier commits, skips the rest of the tick, and makes every later step return the same error.
- [x] A deliberately corrupted amount fails the step with the mismatch.
- [x] Events taken between ticks leave the simulation running correctly.
- [x] Every error has a message saying why.
- [x] All of tickets 02 to 04's behaviours still hold.
- [x] The same model run twice gives identical stocks, flows and events.
- [x] `npm run check` passes.

## Progress

- [x] Phases and processes run in order, one tick at a time
- [x] Processes run on the ticks their period and offset give
- [x] Start refuses bad schedules and worlds that already ran, saying why
- [x] Closing a tick expires non-storable stock
- [x] Closing a tick checks the stocks; a failed step stops the simulation
- [x] Process errors, refusals and repeatability are covered by tests (already worked)
- [x] Review: processes see only the current tick's events; corrupted non-storable stock reports the mismatch
- [x] Review and verification passed
