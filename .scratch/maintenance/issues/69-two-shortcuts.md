# 69: Two shortcuts: phase names with `/`, and capital wear at scale

**Status:** ready-for-agent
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

**Algorithm** (economist, at triage): skip ahead to the next worn unit. The gap to the next worn unit has P(gap > k) = qᵏ, with q = 1 − wear/100,000. Compute qᵏ by integer repeated squaring with 62 fraction bits, draw one keyed uniform per worn unit, and search for the gap. The cost grows with the units worn, not the units held.

## Acceptance criteria

- [ ] A: a manifest with phase `a/b` is refused with `ManifestError`, naming `a/b`. Existing manifests still load.
- [ ] B: below the threshold, every existing business fixture and seed is unchanged.
- [ ] B: above it, over 10,000 seeds with n = 10⁶ and wear = 50, the mean and variance of units worn fall within 4 standard errors of n·p and n·p·(1−p).
- [ ] B: qᵏ never rises as k grows. Its relative error stays within 2·log₂n·2⁻⁶² of exact i128 values for k ≤ 7. This is the reference `survival_q62`.
- [ ] B (amended, decision 3): the sampler's own product H(k) stays within 100,000/wear + 128 ulps of exact qᵏ at 63 fraction bits, tested over the wears {1, 50, 999, 50,000, 99,999} and k up to where H reaches 0. `worn_skipping`'s doc states this bound and the total-variation bound that follows from it.
- [ ] B: draws are keyed per business, so adding a business does not change another's wear.
- [ ] B: cost scales with units worn. At n = 10⁷ and wear 50 it is at least 100 times faster than the per-unit loop, measured by the benchmark (ticket 18).
- [ ] B: capital is conserved, runs are deterministic, and checkpoint-then-resume matches an uninterrupted run.
- [ ] Both `shortcut:` comments are removed.

## Decisions

1. Drafted by the Master from the ticket audit (2026-12-20), on the user's request.
2. Triaged and approved by the economist on the user's delegation (2026-12-20). Part A was approved as written. Part B was approved with the economist's algorithm and proofs.

3. At review (2026-12-23), the reviewer flagged that the sampler's high-bit-first product H(k) can rise with k, while the monotone test covers only `survival_q62`. The economist ruled on the user's delegation. The greedy search always returns a real random variable, so its implied P(G ≥ k) never rises. If |H(j) − qʲ| ≤ d for every j, each draw's survival is off by at most d + 2⁻⁶³, and the count is within (worn + 1)(d + 2⁻⁶³) of Binomial in total variation, which is economically nil. The AC is amended to test H's error bound. The sampler moves to 63 fraction bits in `u64`, with one widening multiply, and its gap search is capped at the bit length of n − position (exact). Both changes are for speed. The economist knows of no cheap way to make H monotone, and none is needed.

## Progress

- A: a manifest with an empty phase name, or one containing `/`, is refused with `ManifestError::BadPhase` naming it. The shortcut in `rules.rs` is removed.
- B1: `maths::survival_q62` gives qᵏ with 62 fraction bits. It never rises as k grows, and stays within the bound for k ≤ 7.
- B2: `maths::worn_skipping` draws Binomial(n, wear/100,000) by skipping ahead to each worn unit, with one draw per worn unit. Mean and variance pass the 4-standard-error check.
- B3: `maths::worn` uses the per-unit loop (`worn_each`) up to `WEAR_LOOP_MAX` = 10,000 units and skips ahead above that.
- B4: the business wear step uses `maths::worn`. At 10⁷ units and wear 50, the benchmark (`econlab_bench::wear_speedup`) measures it at about 137× faster than the per-unit loop in a debug build. Both `shortcut:` comments are gone.
- B6: the sampler works in Q63 `u64` with one widening multiply per step, and its gap search is capped at the bit length of the units left. `maths::tail_q63` exposes its product H(k), which stays within 100,000/wear + 128 ulps of exact qᵏ. The doc states the total-variation bound. The release speed-up at 10⁷ units is about 400×.
- B7: the benchmark report has a `## Wear` section with the unit loop, the wear step and the speed-up.
