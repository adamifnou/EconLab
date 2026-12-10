# 04: Resources and stocks

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 03
**SRS:** 3.2, 4.4, 4.6, 8.3, 16.2, FR-03, AC-02
**ADRs:** 0001, 0002, 0003
**Test seams:**

1. The public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`.
2. `World::check_stocks`, from a unit test inside the kernel that corrupts a stored amount. The public interface cannot produce a mismatch, so seam 1 cannot show the check failing.

**Test command:** `cargo test`

## Goal

A model can declare its own resources, and entities can hold, gain, lose, exchange and transform them. No amount ever appears, disappears or goes below zero without a recorded reason.

## Scope

### 1. Resource definitions

- The model registers a resource: a name, a unit (the smallest one counted, such as grams), a nature (consumable, durable or renewable), and whether it can be stored, transformed and transferred and whether it depends on location.
- Registration is refused, with an error saying why, for an empty or duplicate name or an empty unit.
- Nature and location dependence are recorded labels. The kernel does not act on them.

### 2. Stocks

- Every entity can hold every resource. Its stock of each starts at zero and is never negative.
- Amounts are `i64` counts of the resource's unit.
- An entity cannot end while it holds any stock. The stock must be removed or transferred first, which can be in the same transaction. Ended entities are frozen, so their stock would be stuck forever.

### 3. Operations

All happen inside a transaction, under all of ticket 03's rules: first refusal blocks the commit, rollback undoes everything, and reads see earlier changes.

| Operation | Effect | Examples |
|---|---|---|
| `add` | inflow from outside the model | extraction, import, starting stock |
| `remove` | outflow from the model | consumption, spoilage |
| `transfer` | moves stock between two entities; not a flow | a gift, one side of a sale |
| `transform` | turns one entity's inputs into outputs; inputs are outflows, outputs inflows | 3 flour and 2 labour become 4 bread |
| `expire` | removes all stock of every non-storable resource | unused labour at the end of a tick |

- A refused operation changes nothing, including a `transform` that fails on its last input or output.
- Refused for any operation except `expire`: an unknown resource, an unknown, ended or archived entity, or an amount that is zero or negative.
- Also refused:
  - taking more than the entity holds;
  - a transfer to the same entity, or of a resource that cannot be transferred;
  - a transform with no inputs or no outputs, with a resource listed twice on the same side, or with an input that cannot be transformed. A resource may be on both sides, as seed is; the inputs must be held before any output counts;
  - an inflow that takes the resource's total inflows past the `i64` limit.
- Each successful operation records one change, except `expire`, which records one per stock removed: resources in registration order, then entities in identifier order.
- `add` and `remove` carry no reason of their own. The event's kind gives it.

### 4. Non-storable resources

- They last one tick (SRS 4.6). Beginning a transaction at a later tick is refused while any non-storable stock remains; the caller must first commit an `expire` at the current tick.
- The scheduler ticket will call `expire`. The kernel does not do it silently, because no state may change outside a transaction (SRS 5.1).

### 5. Stock and flow check

- For each resource, the kernel keeps the total inflows and outflows since the world began. Rolled-back flows do not count.
- `check_stocks` confirms for every resource that the sum of all stocks equals inflows minus outflows.
- A caller gets a period's flows by subtracting two readings.

## Interface

All types are public in `econlab_kernel`; public plain-data types derive `Debug, Clone, PartialEq`, and error types implement `std::error::Error` with messages that say why.

```rust
pub struct Resource {
    pub name: String,
    pub unit: String,
    pub nature: ResourceNature,
    pub storable: bool,
    pub transformable: bool,
    pub transferable: bool,
    pub location_dependent: bool,
}

pub enum ResourceNature { Consumable, Durable, Renewable }

pub struct StockFlow { pub inflows: i64, pub outflows: i64 }   // since the world began

impl World {
    pub fn register_resource(&mut self, resource: Resource) -> Result<(), RegistrationError>;
    pub fn resource(&self, name: &str) -> Option<&Resource>;
    pub fn stock(&self, entity: EntityId, resource: &str) -> Result<i64, ResourceError>;   // closed entities too
    pub fn stock_flow(&self, resource: &str) -> Result<StockFlow, ResourceError>;
    pub fn check_stocks(&self) -> Result<(), StockMismatch>;   // first mismatch in registration order
}

impl Transaction<'_> {
    pub fn add(&mut self, entity: EntityId, resource: &str, amount: i64) -> Result<(), ResourceError>;
    pub fn remove(&mut self, entity: EntityId, resource: &str, amount: i64) -> Result<(), ResourceError>;
    pub fn transfer(&mut self, from: EntityId, to: EntityId, resource: &str, amount: i64) -> Result<(), ResourceError>;
    pub fn transform(&mut self, entity: EntityId, inputs: &[(&str, i64)], outputs: &[(&str, i64)]) -> Result<(), ResourceError>;
    pub fn expire(&mut self);
}

pub enum ResourceError {
    UnknownResource(String),
    UnknownEntity(EntityId),
    EntityClosed(EntityId),
    AmountNotPositive(i64),
    NotEnough { entity: EntityId, resource: String, held: i64, needed: i64 },
    SameEntity(EntityId),                // a transfer to itself
    NotTransferable(String),
    NotTransformable(String),
    NoInputs,
    NoOutputs,
    DuplicateResource(String),           // twice on the same side of a transform
    Overflow(String),                    // the resource
}

pub struct StockMismatch { pub resource: String, pub expected: i64, pub actual: i128 }

// Added to ticket 02's and 03's enums:
RegistrationError::{ EmptyResourceName, DuplicateResourceName(String), EmptyUnit(String) }   // String is the resource
EntityError::HoldsStock { entity: EntityId, resource: String }   // ending refused; first resource in registration order
TransactionError::{ ResourceRefused(ResourceError), Unexpired(String) }   // String is the first such resource, in registration order
Change::{
    Added { entity: EntityId, resource: String, amount: i64 },
    Removed { entity: EntityId, resource: String, amount: i64 },
    Transferred { from: EntityId, to: EntityId, resource: String, amount: i64 },
    Transformed { entity: EntityId, inputs: Vec<(String, i64)>, outputs: Vec<(String, i64)> },   // in the order given
    Expired { entity: EntityId, resource: String, amount: i64 },
}
```

`TransactionError::Refused` still carries `EntityError`. Whichever kind of operation was refused first decides which of the two is returned.

## Design limits

- No third-party libraries (ADR 0001).
- All arithmetic on amounts is checked; an overflow is a refusal, never a wraparound or a panic (ADR 0003).
- Rollback costs time in proportion to the transaction's own changes. Reading a stock and `begin` must not search all entities. `expire` and `check_stocks` may.
- The kernel gives no resource special treatment, and has no notion of price, ownership or recipe (SRS 3.2).

## Out of scope

Assets and holders, ownership, storage capacity, spoilage rules, recipes and production functions, depreciation and regeneration, locations, reservation, module-owned state and invariants, money, the scheduler, browser bindings and benchmarks.

## Acceptance criteria

- [ ] A model can register resources and read them back; each bad registration returns the right error and registers nothing.
- [ ] Each operation changes stocks correctly, and is recorded as the right change in its event, in order.
- [ ] Every refusal in Scope 3 returns the right error, changes nothing and blocks the commit.
- [ ] A transfer conserves the total and leaves inflows and outflows unchanged.
- [ ] A transform with one unavailable input changes none of its inputs or outputs.
- [ ] An amount can never go below zero or past the `i64` limit, tested at both limits.
- [ ] An entity holding stock cannot end; after the stock leaves, in the same transaction, it can.
- [ ] With non-storable stock left, a later tick is refused; after `expire` commits it is accepted. `expire` leaves storable stock alone.
- [ ] After any rollback, stocks, inflows and outflows are as they were, including stock held by entities created in that transaction.
- [ ] For every resource, the sum of stocks equals inflows minus outflows after a long mixed sequence of commits and rollbacks, and `check_stocks` reports a deliberately corrupted amount.
- [ ] Every error has a message saying why.
- [ ] All of ticket 02's and 03's behaviours still hold.
- [ ] The same sequence run twice gives identical stocks, flows and events.
- [ ] `npm run check` passes.

## Progress

- [x] Resources register and read back
- [x] Add and remove change stocks and flows, and are recorded
- [x] Refused add and remove change nothing and block the commit
- [x] Transfer moves stock, conserves totals and is not a flow
- [x] Transform turns inputs into outputs, all or nothing
- [x] An entity holding stock cannot end
- [x] Non-storable stock blocks a later tick until it expires
- [x] check_stocks reports the first resource whose stocks and flows disagree
- [x] Errors say why; a long mixed sequence balances and repeats exactly
- [x] Review: economics pass; stocks moved to plain arrays (ADR 0001)
