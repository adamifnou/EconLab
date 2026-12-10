# 02: Entity management and typed schemas

**Status:** resolved
**Level:** Critical
**Blocked by:** 01
**SRS:** 3.2 (Layer 3), 4.1, 4.2, 4.3, 5.1, FR-02
**ADRs:** 0001, 0002, 0003
**Test seams:**

1. The public interface of `econlab-kernel`, called natively from `crates/kernel/tests/`.

**Test command:** `cargo test`

## Goal

A model can declare its own entity types, then create entities of those types, read and change their properties, and move them through their lifecycle. The kernel never needs to know what any type means.

## Scope

### 1. Entity types

- The model registers an entity type: a name, a schema version (whole number) and a list of properties.
- Each property has a name, value type, default, optional unit, mutability and constraints.
- Value types: boolean, integer (`i64`), floating-point (`f64`), string, enumeration and entity reference. Any property can also be declared optional, which allows null.
- Constraints: inclusive minimum and maximum for integers and floats; a list of allowed values for enumerations.
- A unit is a recorded label. The kernel does not interpret it.
- An entity reference has no sensible default entity, so it must be optional and default to null.
- Registration is refused, with an error saying why, for: an empty or duplicate type name, an empty or duplicate property name, a default that breaks its own property's rules, a minimum above its maximum, or an enumeration with no values or duplicate values.

### 2. Entities

- Creating an entity takes a registered type, the creation tick and any starting property values. Properties not given take their defaults.
- Identifiers are assigned in creation order and never reused.
- An entity's identifier, type, creation tick, lifecycle status and properties can all be read.
- Entities are listed in identifier order.

### 3. Properties

- A mutable property can be changed after creation. An immutable one can be set only at creation.
- Every value is checked against its type and constraints, at creation and on each change. NaN and infinite floats are always refused.
- A reference must point to an existing entity that is not ended or archived.

### 4. Lifecycle

| From | Allowed next status |
|---|---|
| Created | Active, Ended |
| Active | Inactive, Ended |
| Inactive | Active, Ended |
| Ended (death or dissolution) | Archived |
| Archived | none |

- Nothing is ever deleted. Ended and archived entities stay readable, so existing references to them still resolve.
- Properties of ended and archived entities cannot be changed.

### 5. Errors

Refused operations return a typed error, never panic, and leave all state unchanged. A refused creation uses up no identifier.

## Design limits

- No third-party libraries (ADR 0001).
- Numeric properties are stored in plain arrays hidden behind the interface, not in one object per entity (ADR 0001).
- SRS 5.1 allows state changes only inside a transaction. Transactions do not exist yet, so this ticket exposes direct changes. The transaction ticket must close that access.

## Out of scope

Resources, assets, transactions, events, module-owned state, location, many-to-many relationships, schema migration, checkpointing, browser bindings and benchmarks. Resolving obligations and contracts when an entity ends waits for the tickets that introduce them.

## Acceptance criteria

- [x] Two types with arbitrary invented names can be registered and used, with no kernel change.
- [x] Each invalid registration listed in Scope 1 is refused, and the type is not registered.
- [x] A registered type's version and property definitions, including units, can be read back.
- [x] A new entity has its given values, defaults for the rest, its creation tick and status Created.
- [x] Identifiers are unique and not reused after entities end; listing is in identifier order.
- [x] Every value type can be stored and read back, including null where optional.
- [x] Wrong types, broken constraints, NaN, infinity, null in a required property, unknown types and properties, changes to immutable properties, and references to missing, ended or archived entities are all refused.
- [x] Every transition in the table works, and every other one is refused.
- [x] Ended and archived entities stay readable but cannot be changed.
- [x] Every refused operation leaves state unchanged, and a refused creation uses up no identifier.
- [x] The same sequence of operations run twice gives identical results.
- [x] `npm run check` passes.

## Interface

Set by the Master so that tests and code agree. All types are public in `econlab_kernel`; public plain-data types derive `Debug, Clone, PartialEq`.

```rust
pub struct World;                       // Default; World::new()
pub struct EntityId;                    // opaque, Copy + Ord; issued by a World

pub struct EntityType { pub name: String, pub version: u32, pub properties: Vec<Property> }
pub struct Property {
    pub name: String,
    pub value_type: ValueType,
    pub optional: bool,
    pub default: Value,
    pub unit: Option<String>,
    pub mutable: bool,
}
pub enum ValueType {
    Boolean,
    Integer { min: Option<i64>, max: Option<i64> },
    Float { min: Option<f64>, max: Option<f64> },   // bounds must be finite
    String,
    Enumeration { allowed: Vec<String> },
    Reference,
}
pub enum Value { Null, Boolean(bool), Integer(i64), Float(f64), String(String), Enumeration(String), Reference(EntityId) }
pub enum Status { Created, Active, Inactive, Ended, Archived }

impl World {
    pub fn register_type(&mut self, entity_type: EntityType) -> Result<(), RegistrationError>;
    pub fn entity_type(&self, name: &str) -> Option<&EntityType>;

    pub fn create_entity(&mut self, type_name: &str, tick: u64, values: &[(&str, Value)]) -> Result<EntityId, EntityError>;
    pub fn entity_ids(&self) -> impl Iterator<Item = EntityId>;          // identifier order
    pub fn type_name(&self, id: EntityId) -> Result<&str, EntityError>;
    pub fn created_at(&self, id: EntityId) -> Result<u64, EntityError>;
    pub fn status(&self, id: EntityId) -> Result<Status, EntityError>;
    pub fn property(&self, id: EntityId, name: &str) -> Result<Value, EntityError>;
    pub fn set_property(&mut self, id: EntityId, name: &str, value: Value) -> Result<(), EntityError>;
    pub fn set_status(&mut self, id: EntityId, status: Status) -> Result<(), EntityError>;
}

pub enum RegistrationError {            // implements std::error::Error
    EmptyTypeName,
    DuplicateTypeName(String),
    EmptyPropertyName,
    DuplicatePropertyName(String),
    MinimumAboveMaximum(String),        // Strings below are the property name
    NonFiniteBound(String),
    NoEnumerationValues(String),
    DuplicateEnumerationValue(String),
    InvalidDefault { property: String, reason: ValueError },
}
pub enum EntityError {                  // implements std::error::Error
    UnknownType(String),
    UnknownProperty(String),
    UnknownEntity(EntityId),
    DuplicateProperty(String),          // same property given twice at creation
    ImmutableProperty(String),
    InvalidValue { property: String, reason: ValueError },
    InvalidTransition { from: Status, to: Status },
    EntityClosed(EntityId),             // property change on an ended or archived entity
}
pub enum ValueError {                   // implements std::error::Error
    NullNotAllowed,
    WrongType,
    NotFinite,
    OutOfRange,
    NotAllowed,                         // not in the enumeration's values
    ReferenceNotFound,
    ReferenceClosed,                    // points to an ended or archived entity
    ReferenceDefault,                   // a reference property's default is not null
}
```

A reference property that is not optional is refused as `InvalidDefault` with `NullNotAllowed` (or `ReferenceDefault` if its default is an entity; any other value is `WrongType`).

## Progress

Behaviours, in order:

- [x] B1 register types and read their definitions back
- [x] B2 refuse bad type and property names
- [x] B3 refuse bad constraints (min above max, non-finite bounds, enumerations)
- [x] B4 refuse defaults that break their own property
- [x] B5 create entities: values, defaults, tick, status, ids in order, every value type and null
- [x] B6 refused creations (unknown type/property, duplicate, bad values) leave state and ids unchanged
- [x] B7 change mutable properties; refuse bad changes, leaving state unchanged
- [x] B8 lifecycle table; ids not reused; every other transition refused
- [x] B9 ended and archived entities are readable, not changeable, not referenceable
- [x] B9b errors are std errors whose messages say why
- [x] B10 same operations twice give identical results

## Notes for later tickets

From the reviews; none is a defect here.

- Obligations: an ended entity is frozen and cannot be newly referenced, so debts must be settled before it ends, in the same transaction or a winding-up stage.
- Time: the caller supplies the creation tick unchecked; the time ticket should supply it.
- Scenarios: an identifier from another `World` is accepted if its number exists here.
- Numbers: a float of `-0.0` passes a minimum of `0.0` and is stored as is.
- Benchmark: properties are found by name on every access, at about 172 ms to read and change ten properties on each of 300,000 entities. A property handle or column access would be faster.
