# 17: Long runs: bounded events, and ticks that ignore the dead

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 16
**SRS:** 3.2, 5.1, 12.3, 15.3, 16.5, 17.2, 19.1 (Long runs), AC-04, AC-05, AC-10, AC-13, AC-20
**ADRs:** 0002, 0004, 0005, 0007
**Test seams:** the public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`; that of `econlab-mechanisms`, from `crates/mechanisms/tests/`.
**Test command:** `cargo test`

## Goal

A run can last decades. Its untaken events no longer pile up in memory without limit, and a tick costs what the living entities cost, however many have ended before.

## Why now

It is the fifth item of Phase 2 (SRS 22). Population and businesses create and end entities all the time: about 27 businesses a year in ticket 16's village, and every death and birth in ticket 15's. Today every tick walks every entity that ever lived, in the kernel's stock check and expiry and in each module's search for active entities. The kernel also keeps every untaken event. Ticket 18, the benchmark, needs both fixed before its 50-year run means anything.

## The idea

Two changes in the kernel, then every module moves onto the second.

- **Event retention.** The caller can say how many ticks of untaken events the kernel keeps. Older untaken events are dropped and counted. A caller that wants the whole history takes the events each tick and stores them itself: the kernel does no disk I/O, so it still runs in the browser. The default keeps everything, as now.
- **The living.** The kernel keeps, for each entity type, the entities that have not ended. Modules ask it for these instead of scanning every entity. Stock checks and expiry touch only what is held. An ended entity's record stays, so references to it and saves still work.

## Scope

### 1. Event retention (kernel)

`Simulation` gains:

| Method | What it does |
|---|---|
| `retain_events(ticks: Option<u64>)` | `None`, the default, keeps every untaken event. `Some(n)` keeps the untaken events of the last `n` completed ticks, besides those of the tick in progress. Takes effect at the start of the next tick. |
| `dropped_events() -> u64` | How many untaken events have been dropped since the simulation started. |

- Dropping happens as a tick starts, oldest first, whole ticks at a time.
- `take_events()` still returns every event not yet taken and not dropped, oldest first, with identifiers and ordering unchanged.
- The setting and the count are not saved in a checkpoint, since events are not either. A loaded model keeps everything until told otherwise, and its count starts at 0.
- `Model` gets both through its existing `Deref` to `Simulation`.

### 2. The living (kernel)

`World` gains `living(type_name: &str)`, which yields, in identifier order, the entities of that type whose status is neither `Ended` nor `Archived`. An unknown type yields nothing.

- Its cost grows with the number it yields, not with the entities ever created.
- Ending or archiving an entity removes it, and creating one adds it, within the transaction that does so. A failed transaction leaves it unchanged.
- `restore` rebuilds it from the snapshot.

The checks each tick ends with (expiry of non-storable stock, and the stock totals check) touch only entities holding something. An ended entity holds nothing, as the kernel already requires.

### 3. Modules use the living

Every scan of `entity_ids()` that runs during a tick moves to `living`: the shared `active` helper in `crates/mechanisms/src/lib.rs`, `population`'s `unended`, and any others. Scans that run only at install may stay.

No module's results change. Every existing test passes unchanged.

### 4. The guide

`docs/creating-worlds.md` gains a short section, *Long runs*:
- the kernel keeps every untaken event unless told otherwise;
- for a long run, either take the events each tick and store what you need, or set `retain_events`;
- `dropped_events` says how many were lost;
- ended entities cost nothing per tick, but each still uses a little memory.

## Interface

`Simulation::retain_events`, `Simulation::dropped_events` and `World::living` are new. Nothing else public changes. The checkpoint format stays at version 1, and a save made before this ticket loads after it.

## Design limits

- The kernel stays free of economic mechanisms (SRS 3.2) and of disk I/O, and still builds for WebAssembly.
- The kernel's public API only grows: nothing existing changes meaning.
- `econlab-model`, the manifest, the snapshot's shape and every module's behaviour do not change. If one must, stop and ask the user.
- Whole numbers only.

## Out of scope

- The benchmark and its report (ticket 18).
- Removing ended entities' records from memory.
- Writing events to disk. That's the caller's job.
- A retention setting in the manifest or the UI.
- Event filtering by kind (SRS 16.5's "configurable significant events").

## Known limits

- Memory still grows slowly with the number of entities ever created, since each ended one keeps its record. SRS 19.1 limits only the cost of a tick by the dead.
- The default keeps every event, so a caller that neither takes events nor sets retention still grows without bound.
- Retention is in ticks, not events: a tick with many events still holds them all.

## Acceptance criteria

- [ ] With `retain_events(None)`, every existing test passes unchanged, and `take_events` behaves as before.
- [ ] With `retain_events(Some(n))`, after each tick the untaken events are exactly those of the last `n` completed ticks plus the current one, in order, with unchanged identifiers. `dropped_events` equals the number dropped. `n` of 0 keeps only the current tick's.
- [ ] Changing the setting mid-run takes effect at the next tick. Taking events resets nothing but what was taken.
- [ ] Over a 10,000-tick run with retention 10, the number of untaken events never exceeds the most produced in any 11 consecutive ticks.
- [ ] `living` yields the right entities in identifier order through creation, activation, deactivation, ending and archiving, including inside a transaction that fails, and after `restore`.
- [ ] A tick's cost does not grow with ended entities. 100 ticks of a world with 100 living entities and 100,000 ended ones take less than 3 times as long as the same world with none, both in the kernel alone and in a village with `population` and `business`.
- [ ] Saving and loading still matches an uninterrupted run on every later day, events included. A checkpoint saved by the code before this ticket loads and runs identically.
- [ ] Two runs with the same seed are identical, and every module's results are unchanged.
- [ ] `econlab-kernel` depends on no economic mechanism and builds for WebAssembly.
- [ ] The guide's section is written.
- [ ] `npm run check` passes.

## Progress

- Event retention: `retain_events` and `dropped_events` keep the last n completed ticks' untaken events.
- `World::living` lists a type's unended entities from a per-type index.
- Each resource keeps only its non-zero stocks, so expiry and the stock check touch only holders.
- Modules' per-tick scans (`active`, `population`'s `unended`) use `living`.
