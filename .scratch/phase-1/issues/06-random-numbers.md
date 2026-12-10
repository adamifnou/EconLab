# 06: Random numbers

**Status:** resolved
**Level:** Critical
**Blocked by:** 05
**SRS:** 2.4, 3.2, 17.1, 17.2, 18.2, 23 (item 10), FR-08, AC-05
**ADRs:** 0001, 0002, 0003, and 0004 (new, see Scope 5)
**Test seams:**

1. The public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`.
2. The private SipHash function, from a unit test inside the kernel, because its published test values cannot be checked through seam 1.

**Test command:** `cargo test`

## Goal

A process can draw random numbers that are the same on every run with the same seed, and that do not shift because something unrelated drew more or fewer numbers.

## The idea

A usual generator is one long list that everybody takes from, so one extra draw changes everyone's luck afterwards. Here each number is instead calculated from *what it is for*: the seed, process, stream name, tick, entity and how many were drawn before it. Three things follow:

- Two runs of an experiment give the same entity the same luck, even after the runs diverge (SRS 17.2 and 23, item 10).
- Processes stay stateless, as ticket 05 requires.
- A checkpoint need only save the seed.

The limit: entity ids are issued in creation order. If two runs create entities differently, the same id can mean different entities from then on.

## Scope

### 1. Seed

- `Simulation::start` takes a `u64` seed, readable as `seed()`. Any value is valid.

### 2. Streams

- In a process, `tick.random("name")` gives a stream that depends on the seed, process name, stream name and tick. Streams that differ in any of them are independent.
- `random.for_entity(id)` gives a stream for one entity. It can be repeated for pairs, and order matters: `a` then `b` differs from `b` then `a`.
- `for_entity` ignores how many numbers were already drawn from its parent.
- Asking for the same stream twice in one process run starts the same numbers again. This is documented on `Tick::random`, not refused.
- `Random::new(seed, "name")` serves the model's setup, before a `Simulation` exists. It never shares numbers with a process.

### 3. Drawing

- `next_u64`: any 64-bit number.
- `fraction`: an `f64` from 0 up to but not including 1.
- `between(min, max)`: a whole number, both ends included, each equally likely. It works for the whole `i64` range and is refused if `min` is above `max`, drawing nothing.
- `shuffle`: puts a list in random order, each order equally likely.

### 4. Exact calculation

Fixed, so results can be checked independently. Numbers are `u64`, little-endian, and arithmetic wraps. Text is its byte length followed by its UTF-8 bytes. `sip(k0, k1; message)` is SipHash-2-4 with 64-bit output.

| Step | Result |
|---|---|
| Stream key, for lane `n` = 0 and 1 | `key[n] = sip(seed, n; process, name, tick)` |
| Setup stream key | the same, with process `""` and tick 0 |
| Entity key, for lane `n` = 0 and 1 | `key'[n] = sip(key[0], key[1]; id, n)` |
| Draw number `i`, from 0 | `x = sip(key[0], key[1]; i)` |
| `fraction` | `(x >> 11) / 2^53` |
| `between` | with `n = max - min + 1` and exact products: draw until `(x * n) mod 2^64 >= 2^64 mod n`, then `min + floor(x * n / 2^64)`. Changing a limit slightly thus changes results only slightly, so runs with different limits stay comparable |
| `shuffle` | for `i` from the last index down to 1: swap items `i` and `between(0, i)` |

The entity with `id` 0 is the first one created in the world.

### 5. Decision record

The Master adds `docs/adr/0004` for this choice, since changing it later changes every result. SipHash is small enough to write without a library and has published test values. Rust's built-in hasher is not used because its algorithm may change between Rust versions.

## Interface

All types are public in `econlab_kernel`. `RandomError` derives `Debug, Clone, PartialEq` and implements `std::error::Error` with a message that says why.

```rust
impl Simulation {
    pub fn start(world: World, schedule: Schedule, seed: u64) -> Result<Simulation, ScheduleError>;
    pub fn seed(&self) -> u64;
}

impl Tick<'_> {
    pub fn random(&self, stream: &str) -> Random;
}

#[derive(Debug, Clone)]
pub struct Random;                 // owns its state; does not borrow the world

impl Random {
    pub fn new(seed: u64, stream: &str) -> Random;
    pub fn for_entity(&self, id: EntityId) -> Random;
    pub fn next_u64(&mut self) -> u64;
    pub fn fraction(&mut self) -> f64;
    pub fn between(&mut self, min: i64, max: i64) -> Result<i64, RandomError>;
    pub fn shuffle<T>(&mut self, items: &mut [T]);
}

pub enum RandomError {
    EmptyRange { min: i64, max: i64 },
}
```

## Design limits

- No third-party libraries (ADR 0001).
- No threads, clocks or unordered maps (ADR 0002).
- A draw's cost does not depend on the number of entities, streams or ticks.
- Stream names mean nothing to the kernel (SRS 3.2). SRS 17.2's list is an example for models.

## Out of scope

Normal and other distributions, weighted choices, percentage chances (`fraction() < p` does it), declaring streams or the seed in the Model Manifest, checkpoints, experiments over several seeds, security use, browser bindings and benchmarks.

## Acceptance criteria

- [x] SipHash matches its published test values.
- [x] Draws match values calculated outside the kernel from Scope 4, for a setup stream, a process stream and an entity stream.
- [x] Changing any one of seed, process, stream name, tick or entity changes the numbers.
- [x] Extra draws in one process, stream or entity leave all others unchanged, and so does adding a new process.
- [x] `for_entity` gives the same numbers however many its parent has drawn, and order matters for pairs.
- [x] `fraction` stays at or above 0 and below 1. Over 100,000 draws, its mean is within 0.01 of 0.5. The same holds for the first draw of each of 100,000 neighbouring entities.
- [x] `between` returns both ends, never goes outside them, handles `min == max` and the whole `i64` range, and refuses `min > max` with a message saying why. Over 100,000 draws from 10 values, each comes up 9,500 to 10,500 times.
- [x] `shuffle` keeps every item, handles lists of 0 and 1, and over 60,000 shuffles gives each order of 3 items 9,500 to 10,500 times.
- [x] A model using random numbers, run twice with one seed, gives identical stocks, flows and events. Another seed gives different ones.
- [x] All of tickets 02 to 05's behaviours still hold. Their tests change only to pass a seed.
- [x] `docs/adr/0004` records the choice.
- [x] `npm run check` passes.

## Progress

- Review decision (user, 2026-12-10): `between` scales its draw instead of taking a remainder, so runs with different limits stay comparable (SRS 17.2)
- [x] A simulation takes and reports a seed
- [x] SipHash matches its published test values
- [x] Setup streams draw the specified numbers
- [x] Process streams draw the specified numbers
- [x] Entity streams draw the specified numbers
- [x] Fractions
- [x] Whole numbers in a range
- [x] Shuffles
- [x] Independence and repeatability are covered by tests (already worked)
- [x] Ranges scale their draws
- [x] Review and verification passed
