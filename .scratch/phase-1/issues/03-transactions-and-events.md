# 03: Transactions and events

**Status:** resolved
**Level:** Critical
**Blocked by:** 02
**SRS:** 3.2, 5.1, 5.2, 5.3, 5.4, 12.3, 16.5, FR-04, FR-05, AC-04
**ADRs:** 0001, 0002
**Test seams:**

1. The public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`.

**Test command:** `cargo test`

## Goal

Entities can be created and changed only inside a transaction. A transaction either commits completely and records one permanent event saying what changed, or has no effect at all.

## Scope

### 1. Transactions

- Beginning a transaction takes a kind, a tick, an optional source entity, related entities and causes (earlier events). The kind is a label the model chooses; the kernel does not interpret it.
- Beginning is refused, with an error saying why, for: an empty kind, a tick earlier than the last committed transaction's, a source or related entity that does not exist, or a cause that is not a committed event.
- Source and related entities may be ended or archived, so that a death or a settlement can still name them.
- Inside a transaction, entities can be created, their properties changed and their status changed, under all of ticket 02's rules. A new entity's creation tick is the transaction's tick.
- Operations apply in order. Reads inside the transaction see its own earlier changes, so an entity created in it can be used straight away.
- Only one transaction can be open at a time.

### 2. Commit and rollback

- Committing keeps every change and records one event.
- Dropping a transaction without committing undoes everything.
- If any operation was refused, committing undoes everything and returns the first refusal, even if the caller ignored it.
- Committing a transaction with no changes is refused.
- After any rollback, every entity, property, status and event is as it was before the transaction began. No entity or event identifier is used up, and the last committed tick is unchanged. An entity identifier obtained from a rolled-back transaction must not be kept: the next creation may issue it again.

### 3. Events

- An event has an identifier, kind, tick, source, related entities, causes and a list of changes in the order they were made.
- A change is an entity created, a property changed (with its values before and after) or a status changed (before and after). Every successful operation is listed, even one that sets a property to the value it already had.
- Identifiers are assigned in commit order and never reused.
- Events can be read in identifier order but never changed.
- The caller can take all recorded events out of the world, to save or drop them (ADR 0001). Identifiers continue from where they were, and later events may still name taken events as causes.

### 4. Close direct access

- `World`'s `create_entity`, `set_property` and `set_status` stop being public. Reading and type registration stay as they are: registration sets up the model and is not a change of economic state.
- Ticket 02's tests move to transactions. Their expected results do not change, except that tests of refused operations also see the transaction refused.

## Interface

All types are public in `econlab_kernel`; public plain-data types derive `Debug, Clone, PartialEq`.

```rust
pub struct EventId;                     // opaque, Copy + Ord; issued by a World

pub struct TransactionInfo {
    pub kind: String,
    pub tick: u64,
    pub source: Option<EntityId>,
    pub related: Vec<EntityId>,
    pub causes: Vec<EventId>,
}

impl World {
    pub fn begin(&mut self, info: TransactionInfo) -> Result<Transaction<'_>, TransactionError>;
    pub fn events(&self) -> &[Event];               // identifier order
    pub fn take_events(&mut self) -> Vec<Event>;    // leaves none behind
}

pub struct Transaction<'a>;             // Deref<Target = World> for reading; Drop rolls back

impl Transaction<'_> {
    pub fn create_entity(&mut self, type_name: &str, values: &[(&str, Value)]) -> Result<EntityId, EntityError>;
    pub fn set_property(&mut self, id: EntityId, name: &str, value: Value) -> Result<(), EntityError>;
    pub fn set_status(&mut self, id: EntityId, status: Status) -> Result<(), EntityError>;
    pub fn commit(self) -> Result<EventId, TransactionError>;
}

pub struct Event {
    pub id: EventId,
    pub info: TransactionInfo,
    pub changes: Vec<Change>,
}

pub enum Change {
    Created { entity: EntityId },
    Property { entity: EntityId, name: String, before: Value, after: Value },
    Status { entity: EntityId, before: Status, after: Status },
}

pub enum TransactionError {             // implements std::error::Error
    EmptyKind,
    TickInPast { last: u64, given: u64 },
    UnknownEntity(EntityId),            // source or related
    UnknownCause(EventId),
    NothingToCommit,
    Refused(EntityError),               // the first refused operation
}
```

## Design limits

- No third-party libraries (ADR 0001).
- A rollback costs time in proportion to the transaction's own changes. Never copy the whole world: at 300,000 entities that would happen on every transaction.
- The kernel gives no kind, source or change special treatment (SRS 3.2).

## How this meets SRS 5.2

The seven lifecycle steps map to this ticket as follows:

| Step | Here |
|---|---|
| Creation | `begin` |
| Validation | `begin`, then each operation |
| Reservation | not needed while only one transaction runs at a time (SRS 5.4) |
| Authorization | waits for the tickets that add rules and ownership |
| Execution | each operation |
| Commitment, event recording | `commit` |

Nothing in this ticket reacts to events, so they cannot cascade. Limiting cascades and duplicate commands (SRS 12.3, 23) waits for the scheduler ticket.

## Out of scope

Resources and assets, money, module-owned state and invariants, authorization, competing proposals, scheduling, the simulation calendar, logging failed transactions, choosing which events to keep, saving events to disk, checkpointing, browser bindings and benchmarks.

## Acceptance criteria

- [x] A committed transaction keeps all its changes and records one event with the right kind, tick, source, related entities, causes and changes, in order, with values before and after.
- [x] Creating an entity and referring to it within the same transaction works, and reads inside the transaction see its changes.
- [x] A transfer between two entities whose second half is refused leaves both exactly as they were (AC-04).
- [x] A dropped transaction undoes creations, changes of every value type including null, and status changes, including several changes to the same property.
- [x] A transaction with a refused operation cannot commit, even if the caller ignores the refusal, and returns the first refusal.
- [x] Each refusal in Scope 1 and a transaction with no changes return the right error and change nothing.
- [x] After any rollback, the next entity and event identifiers and the earliest allowed tick are the same as if the transaction had never begun.
- [x] Taken events are gone from the world, later identifiers continue from them, and they can still be named as causes.
- [x] Every error has a message saying why.
- [x] Outside a transaction, entities cannot be created or changed through the public interface.
- [x] All of ticket 02's behaviours still hold.
- [x] The same sequence of transactions run twice gives identical state and events.
- [x] `npm run check` passes.

## Delivery notes

- Build Scopes 1 to 3 first, with the direct methods still public. Then `qa` moves ticket 02's tests to transactions (`test:`), and `dev` makes the methods private (`refactor:`). The compiler proves the access is closed, so that step needs no failing test.

## Progress

Behaviours, in order:

- [x] B1 committed transactions keep their changes and record one event each
- [x] B2 dropping undoes everything, including identifiers and the earliest tick
- [x] B3 a refused operation prevents the commit; a failed transfer leaves both sides as they were
- [x] B4 bad beginnings and empty commits are refused
- [x] B5 events can be taken out; identifiers and causes continue
- [x] B6 errors are std errors whose messages say why
- [x] B7 same transactions twice give identical state and events
- [x] B8 ticket 02's tests use transactions; direct access is closed

## Notes for later tickets

From the reviews; none is a defect here.

- Accounting and saved events: a `Created` change holds only the entity's identifier, not its type or starting values. Saved events alone therefore cannot show how much a creation added, or rebuild the world. Decide before either ticket whether to add them.
- API: leaking a `Transaction` with `mem::forget` skips the rollback. It is documented on the type; a closure-style interface would rule it out.
- Resources: a one-sided transfer that breaks no constraint still commits. Conservation needs the invariants ticket.
