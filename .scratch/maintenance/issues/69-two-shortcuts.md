# 69: Two shortcuts: phase names with `/`, and capital wear at scale

**Status:** needs-triage
**Level:** Critical (part B changes how random draws are made)
**Blocked by:** none
**SRS:** 12.2, 17.2, 23.9
**Test seams:** manifest loading in `crates/model/tests/`; `business` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

The ticket audit of 2026-12-20 found two `shortcut:` comments that no ticket covers. Each part may be delivered on its own, part A first.

**A. Phase names with `/`** (`crates/model/src/rules.rs:130`). Module processes are named `<module>/<name>`, and the manifest's rules run as `rules:<phase>`. Phase names are never checked, so a phase containing `/` could clash with a module's process name. Refuse a manifest whose phase name is empty or contains `/`, naming the phase.

**B. Capital wear at scale** (`crates/mechanisms/src/business.rs:281`). Wear makes one random draw per unit of capital, so a run's cost grows with the capital held. That is fine at thousands of units and slow at millions. Draw the number of worn units per business at once instead, with these constraints:

- integers only, bit-identical across platforms (ADR 0002, ADR 0013);
- exactly Binomial(n, wear/100,000), or a stated, tested bound on the error;
- the per-unit loop stays in use below a threshold (for example n ≤ 10,000), so every existing fixture and seed gives the same result.

The algorithm is chosen at triage. Candidates include geometric skipping with integer waiting times, and an exact integer inversion.

## Acceptance criteria

- [ ] A: a manifest with phase `a/b` is refused with `ManifestError`, naming `a/b`. Existing manifests still load.
- [ ] B: below the threshold, every existing business fixture and seed is unchanged.
- [ ] B: above it, over 10,000 seeds with n = 10⁶ and wear = 50, the mean and variance of units worn fall within 4 standard errors of n·p and n·p·(1−p).
- [ ] B: one run with 10⁷ units of capital takes no longer than one with 10⁴, within a factor of 10. Measured by the benchmark (ticket 18).
- [ ] B: capital is conserved, runs are deterministic, and checkpoint-then-resume matches an uninterrupted run.
- [ ] Both `shortcut:` comments are removed.

## Decisions

1. Drafted by the Master from the ticket audit (2026-12-20), on the user's request.

## Progress
