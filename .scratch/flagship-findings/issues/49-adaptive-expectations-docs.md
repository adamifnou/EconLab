# 49: Document `adaptive_expectations`, including its unbounded carry property

**Status:** resolved
**Level:** Light
**Blocked by:** none
**SRS:** 15.2
**Test seams:** none
**Test command:** `cargo test` (the guide is a doctest)

## Goal

Building the flagship model, the economist hit: `module adaptive_expectations failed to install: property shortfall_carry of type household has a maximum`. Any property a module writes must have no maximum (`crates/mechanisms/src/check.rs:32`), but the module's own comment says the carry "should be 0..99" (`adaptive_expectations.rs:9`), which invites a bounded property. `docs/creating-worlds.md` does not cover the module at all (report §7.1).

## Acceptance criteria

- [x] The comment at `adaptive_expectations.rs:9` and `description.constraints` say that `expected` and `carry` must be mutable with no maximum, even though carry stays within 0..99.
- [x] `docs/creating-worlds.md` gets a section on the module, with a doctested example like the other module sections. It covers the parameters and their units (hundredths), the information-phase timing, that only one instance is allowed, and the refusal message.
- [x] `docs/models` is unchanged (no example uses the module), and `cargo test` passes.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-19). Fix the documentation, not the check: the rule that a written property has no maximum is general and prevents refusals in the middle of a run.

## Progress

- Comment, constraints and the creating-worlds section with a doctest (expectation 11250 after two days at speed 50) done. cargo test: 422 passed.
