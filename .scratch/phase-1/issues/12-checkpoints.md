# 12: Saving and resuming a simulation

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 11
**SRS:** 3.2, 5.1, 15.1, 15.3, 17.1, 18.2, 18.3, 19.2, 19.3, FR-24, AC-05, AC-10, AC-13
**ADRs:** 0001, 0002, 0003, 0004, 0005, 0006, and 0007 (new, see Scope 4)
**Test seams:** the public interfaces of `econlab-kernel`, `econlab-model` and `econlab-mechanisms`, called natively from each package's `tests/`.
**Test command:** `cargo test`

## Goal

A running simulation can be saved as text. Loaded again later, it carries on exactly as if it had never stopped.

## Why now

Simple checkpointing is the last item of Phase 1. It also writes a manifest as text for the first time, which the first job of Phase 2, worlds kept in files, can reuse.

## The idea

Processes keep no state (ADR 0005) and random numbers need only the seed (ADR 0004). So a checkpoint holds two things:

| Part | What it is |
|---|---|
| Manifest | everything needed to start the simulation again |
| State | what has changed since: the entities, the stocks and the tick |

Loading starts the manifest as usual, which checks it and installs its modules. It then replaces day 0's state with the saved one.

## Scope

### 1. The kernel's state

`Simulation::snapshot` copies out, and `Simulation::restore` puts back:

- each entity's type, status, creation tick and property values;
- each resource's stocks, total inflows and total outflows;
- the last completed tick, and the next event's number.

A simulation that stopped with an error cannot be saved, since its last day is half done.

`restore` checks the whole snapshot first. A refusal leaves the simulation as it was. It refuses:

- a type or resource the simulation does not have, or one that is missing;
- a property value its type does not allow, or a reference to an entity that does not exist (one to an ended entity is fine);
- a negative stock, or stocks that do not match the totals;
- stock of a non-storable resource, or held by an ended entity;
- an entity created after the saved tick.

### 2. Events

Saved text holds no events, as a long run has too many. Whoever wants them calls `take_events` before saving. After loading, `take_events` starts empty, and numbering carries on, so no two events share a number.

### 3. The saved text

| Line | Contents |
|---|---|
| First | `econlab-checkpoint 1 <checksum>`, where 1 is the format's version |
| Rest | JSON holding the manifest and the state |

The checksum is FNV-1a (64-bit), as 16 hexadecimal digits, over every byte after the first line. Any single changed byte is always caught.

`Model::load` checks in this order, and stops at the first failure:

1. the first line, then the format's version, then the checksum;
2. the JSON: unknown, repeated or missing fields are refused;
3. the manifest, exactly as `Model::start` checks it, including engine and module versions;
4. the state, as in Scope 1.

Saving the same simulation twice gives the same text, and every value survives exactly.

### 4. ADR 0007

The JSON is written and read with `serde` and `serde_json`, EconLab's first third-party libraries. ADR 0007 records why:

- they are the standard choice in Rust, and work in WebAssembly;
- a hand-written JSON reader is risky code to own, since it reads files that may be damaged;
- `serde_json` keeps 64-bit whole numbers exact. Decimals need its `float_roundtrip` feature.

## Interface

```rust
// econlab_kernel

/// A simulation's state between two ticks. Opaque, but can be written and read with serde.
pub struct Snapshot { /* private */ }

impl Simulation {
    /// Refused, with the error that stopped it, if the simulation has stopped.
    pub fn snapshot(&self) -> Result<Snapshot, StepError>;
    /// Replaces the state, or changes nothing and says why not.
    pub fn restore(&mut self, snapshot: &Snapshot) -> Result<(), RestoreError>;
}

// econlab_model

impl Model {
    pub fn save(&self) -> Result<String, StepError>;
    pub fn load(text: &str, catalogue: &[Module]) -> Result<Model, LoadError>;
}
```

`RestoreError` and `LoadError` follow the style of the existing errors. Each has a message saying why, and `LoadError` keeps the `ManifestError` or `RestoreError` behind it.

## Design limits

- The kernel knows nothing of manifests, files or JSON. It only makes its types readable by `serde`.
- `econlab-mechanisms` does not change: no module does anything to be saved.
- Saving and loading cost time in proportion to the size of the world.
- Damaged text never causes a panic.

## Out of scope

Reading and writing files on disk; manifest files and how people edit them; autosave; loading saves from older versions; saving events; compression; browser bindings.

## Known limits

- The engine's version is still `0.1.0`, so until it changes, a save cannot tell that the engine did.
- The checksum catches accidents, not tampering. Someone who edits a save and fixes its checksum could change the amount of money.
- Text is larger than a binary format. It is easier to inspect, and a later format can replace it.

## Acceptance criteria

- [ ] For `village()`, `money_village()` and a village short of bread, a run saved and loaded after day 100 matches an uninterrupted one on each day to 365: the same entities, properties, statuses, stocks, flows and events, with the same event numbers.
- [ ] The same holds when saved at day 0, and when saved and loaded after every day for 30 days.
- [ ] Loading and saving again gives the same text.
- [ ] Every kind of property value survives exactly, including null, the `i64` limits, long decimals, `-0.0` and text with quotes, line breaks and emoji. So do seeds up to the `u64` limit.
- [ ] Every status, and entities created or ended during the run, survive. A reference to an ended entity survives.
- [ ] A process that runs every 7 days still runs on the same days after loading.
- [ ] `fixed_money` still refuses to make money after loading.
- [ ] Changing any one byte of a save, or cutting it short anywhere, is refused without a panic.
- [ ] Each refusal in Scopes 1 and 3 is returned with a message naming the cause, when the checksum is right.
- [ ] A refused `restore` leaves the simulation able to carry on as if it had not been tried.
- [ ] A stopped simulation refuses to be saved, with the error that stopped it.
- [ ] The kernel mentions no manifest, file or JSON, `econlab-mechanisms` is unchanged, and all of tickets 02 to 11's behaviours still hold.
- [ ] `npm run check` passes.

## Progress

- [x] 1. Kernel: `snapshot` and `restore` carry on exactly (tests/snapshot.rs in the kernel)
- [x] 2. Model: `save` and `load` carry on exactly (tests/checkpoints.rs in the mechanisms)
- [x] 3. Saves with unknown, repeated or missing fields are refused (tests/checkpoints.rs in the model)
- [x] 4. Invalid states are refused (tests/checkpoints.rs in the model)
- [x] 5. Tests for the remaining criteria; all passed at once
- [x] 6. Review findings: decimals held exact by a test; counters near the limit and huge ids refused
