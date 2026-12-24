# 68: The mean price an agent sees (full information)

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**SRS:** 7.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's households plan consumption from P_h, the mean price of their 7 known sellers (eq 11, p.108). This is a limited-information view: each household sees only the sellers it knows (ticket 40). Ticket 41 should not compute it, so that 41 stays independent of any one information rule.

Build an opt-in rule that writes, for each agent, the mean of a named property over sellers into a named property of the agent. It runs on a period (`every`, `at`). Ticket 41 reads the result.

This ticket builds the **full-information mode**: the mean over all active sellers of a named type. Village models need it, since they have no known sellers (ticket 70). Ticket 71 adds the known-sellers mode after ticket 40.

- **Rounding** (protocol §8.7). Round the mean to the nearest whole unit. Break ties, possible when the number of sellers is even, by round half to even.
- An agent with no known sellers keeps its last value. It starts at a manifest value.

## Acceptance criteria

- [ ] Seven sellers at 10, 10, 10, 10, 10, 10, 11 give 10. Six sellers at 10, 10, 10, 11, 11, 11 (a mean of 10.5) give 10. At 11, 11, 11, 12, 12, 12 they give 12.
- [ ] With no active sellers, the agent keeps its value.
- [ ] Runs are deterministic. Without the rule, existing fixtures are unchanged.

## Decisions

1. Drafted by the Master on the economist's ruling (2026-12-20), on the user's request.
2. Split at the economist's triage of 70 (2026-12-20): full information here, with no blocker; known sellers in 71.

## Progress

- Behaviour 1: `mean_price` writes the rounded mean of all active sellers' prices to every agent (seven sellers at 10×6, 11 give 10).
- Behaviour 2: ties round half to even (10.5 → 10, 11.5 → 12). The test passed at once, since dev had written the rounding; a mutation check showed it fails without it.
- Behaviour 3: with no active sellers each agent keeps its manifest value. Passed at once; a mutation that writes 0 makes it fail at the assertion.
- Behaviour 4: runs on its period with `every` and `at` (start or end). Passed at once; mutations of every and offset each fail it.
- Behaviour 5: two identical runs give identical state and events. Without the rule, existing fixtures are unchanged (full suite green).
- Behaviour 6: install refuses a missing agent type, seller type, price or mean, an immutable mean and an unknown `every`. Both passed at once; mutations of the checks fail them.
- Review fix: inactive sellers and agents are ignored (test, mutation-checked); `every` is required like in sibling modules; parity uses rem_euclid.
