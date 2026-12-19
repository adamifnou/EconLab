# 49: Document `adaptive_expectations`, including its unbounded carry property

**Status:** needs-triage
**Level:** Light
**Blocked by:** none
**SRS:** 15.2
**Test seams:** none
**Test command:** none

## Goal

Building the flagship model, the economist hit: `module adaptive_expectations failed to install: property shortfall_carry of type household has a maximum`. Any property a module writes must have no maximum (`crates/mechanisms/src/check.rs:32`), but the module's own comment says the carry "should be 0..99" (`adaptive_expectations.rs:9`), which invites a bounded property. `docs/creating-worlds.md` does not cover the module at all (report §7.1).

## Acceptance criteria

- [ ] The comment at `adaptive_expectations.rs:9` and the module's `description.constraints` say the carry property must have no maximum.
- [ ] `docs/creating-worlds.md` has a section on `adaptive_expectations`: its parameters, the properties it needs and an example.
- [ ] `docs/models/` is regenerated if the description text changed, and `cargo test` passes.

## Decisions

1. Drafted by the Master from the flagship report (2026-12-19), on the user's request.

## Progress
