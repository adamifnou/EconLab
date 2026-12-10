# 10: Money that cannot leak

**Status:** ready-for-agent
**Level:** Critical
**Blocked by:** 09
**SRS:** 2.1, 2.3, 3.1 (Layer 3), 3.2, 4.6, 5.3, 6.1, 6.2, 16.1, 16.3, FR-05, FR-06, AC-03, AC-04, AC-13
**ADRs:** 0001, 0002, 0003, 0005, and 0006 (new, see Scope 4)
**Test seams:** the public interfaces of `econlab-kernel`, `econlab-model` and `econlab-mechanisms`, called natively from each package's `tests/`.
**Test command:** `cargo test`

## Goal

A model can have money. Whatever its modules do, no payment can create or destroy any. Models without money are unaffected.

## Why now

Posted prices are the last allocation module of Phase 1, and they need something to pay with. This ticket adds only the money and its guard. Wages and prices come next.

## The idea

| Part | Package | Job |
|---|---|---|
| Invariants | kernel | a module registers a check, and the kernel refuses any transaction that fails it |
| `fixed_money` | mechanisms | registers one check: no transaction changes the total amount of money |

The kernel runs the checks without knowing what they mean (SRS 3.1, Layer 3).

Money is an ordinary property, such as `money`, on every entity type that can hold it. Whoever pays changes two properties in one transaction: less for the payer, more for the payee.

## Scope

### 1. Invariants in the kernel

- A world holds named checks, in the order they were added. An empty or repeated name is refused.
- `commit` first gives the errors it gives today. It then runs each check on the transaction's changes and the world as it would be after them. The first failure undoes the transaction and is returned, naming the check and its reason.
- A check only reads. Adding one does not check what is already in the world.
- The kernel's own expiry of unused stock is checked too. If a check refuses it, the tick, or the start, fails with that error instead of a panic.

### 2. Invariants in modules

`Setup::add_invariant` adds a check. Its full name is `<module id>/<name>`, as for processes, so two modules cannot clash.

### 3. The module `fixed_money`

Version 1, category Finance, providing the interface `money` version 1. One parameter: `property`, the name of the money property, with no default.

**The check**, named `supply`. For every entity that a transaction touches:

- *Change in money* is what it holds after, minus what it held before. An entity created in the transaction held 0 before. An entity whose type has no such property always holds 0.
- The changes must add up to exactly 0.
- An entity that is ended must hold 0, as the kernel already requires of its stock. Its money must be paid to someone first, in the same transaction or earlier.

So the money in the starting world, when the module installs, is all there will ever be. This is SRS 6.2's fixed monetary supply.

A payment the payer cannot afford needs no new check: the property's minimum of 0 already refuses it.

Example, starting from A 10, B 5 and C 0:

| Transaction | Result |
|---|---|
| A pays B 4 | 6, 9, 0 |
| A pays B 4 and C 6 | 0, 9, 6 |
| A pays B 11 | refused by the property's minimum |
| A gains 1 | refused: the total would change by +1 |
| A loses 1 | refused: the total would change by -1 |
| A pays 5 to a new entity D, created holding 5 | 5, 5, 0, and D 5 |
| D is created holding 5 | refused |
| A is ended | refused: it holds 10 |
| A pays B 10 and is ended | B 15, C 0 |

**Installing.** The module refuses to install, saying why, if:

- no entity type has the property;
- in any type that has it, the property is not a required, mutable whole number with a minimum of 0 and no maximum;
- all the money adds up to more than `i64::MAX`.

### 4. Decision record

The Master adds `docs/adr/0006`: money is a property guarded by an invariant, not a resource.

- *Why not a resource:* it would mix money with physical goods (SRS 2.3), and the kernel would let any module add or remove it as freely as bread.
- *Consequence:* physical checks cover goods, and the module's own check covers money, so either can be used without the other.

## How this meets FR-06 and AC-03

With a fixed supply and no debt, an entity's only financial asset is its money and it has no liabilities. So its equity equals its money, and `Assets = Liabilities + Equity` always holds. The two property changes of a payment are its balanced entries. Separate accounts for assets, debts and income are added with the first debts, in Phase 3.

## Interface

```rust
// econlab_kernel

pub struct Invariant {
    pub name: String,
    /// Says why the changes are refused. Receives the world with the changes already made.
    pub check: Box<dyn Fn(&World, &[Change]) -> Result<(), Box<dyn std::error::Error>>>,
}

impl World {
    pub fn add_invariant(&mut self, invariant: Invariant) -> Result<(), RegistrationError>;
    /// In registration order.
    pub fn entity_types(&self) -> impl Iterator<Item = &EntityType>;
}

// New error variants, each with a message saying why:
// RegistrationError::EmptyInvariantName, DuplicateInvariant(String)
// TransactionError::Invariant { name: String, reason: String }
// ScheduleError::Refused(TransactionError)
// StepError::Refused { tick: u64, error: TransactionError }

// econlab_model

impl Setup<'_> {
    pub fn add_invariant(&mut self, invariant: Invariant) -> Result<(), RegistrationError>;
}
```

## Design limits

- No third-party libraries (ADR 0001); no threads, clocks or unordered maps (ADR 0002).
- The kernel and `econlab-model` never mention money.
- With no invariants, `commit` costs what it does today.
- The `supply` check costs time in proportion to the transaction's own changes (times the logarithm of their number at most), never to the size of the world.
- Sums in the check use `i128`, so they cannot overflow.

## Out of scope

Prices, wages and any module that pays; `village()`, which stays without money; printing or destroying money; several kinds of money; debts, banks, interest and insolvency; accounts for income and spending; who is allowed to pay (ownership); checkpoints.

## Acceptance criteria

- [ ] A transaction that fails a check leaves the world, events and next identifiers as they were, and returns `TransactionError::Invariant` with the check's name and reason. A later valid transaction commits.
- [ ] A check sees the changes and the world after them. Checks run in order and stop at the first failure. A refused operation or an empty transaction gives its existing error, without running any.
- [ ] An empty or repeated invariant name is refused. Two modules using the same name both work.
- [ ] A check that refuses the kernel's expiry stops a step, or the start, with the new error, not a panic.
- [ ] Every row of Scope 3's example gives the result shown.
- [ ] Changing the same entity's money several times in one transaction counts only the overall change.
- [ ] An entity whose type has no money property can be created, changed and ended freely.
- [ ] Amounts near the `i64` limit never overflow or panic, and can be paid in full.
- [ ] Each refusal in Scope 3's Installing is returned, naming the property.
- [ ] The village with money added (households starting with 100 each and the bakery with 0) matches ticket 08's table for 365 days, with everyone's money unchanged. A test module that makes a random valid payment each day leaves the total at 1,000 every day.
- [ ] A test module that makes money during a run stops the simulation with an error naming `fixed_money/supply`.
- [ ] Two runs with the same seed are identical.
- [ ] The village without `fixed_money` behaves exactly as before, and all of tickets 02 to 09's behaviours still hold.
- [ ] `econlab-kernel` and `econlab-model` contain no mention of money.
- [ ] `npm run check` passes.

## Progress

- Invariants: a failing check undoes the transaction and returns its name and reason.
- An empty or repeated invariant name is refused.
- Checks see the changes and the world after them, in order (passed at once).
- A check that refuses expiry stops the start or a step with an error.
- `World::entity_types` lists types in registration order.
- `Setup::add_invariant` adds a check named `<module id>/<name>`.
- `fixed_money` refuses any transaction that changes the total, as the example table shows.
- `fixed_money` refuses to install over an unsuitable property or too much money.
- Netting, other types, i64 limits and village runs with money (all passed at once).
- Review fix: the guard also holds for types registered after it, and refuses debt.
