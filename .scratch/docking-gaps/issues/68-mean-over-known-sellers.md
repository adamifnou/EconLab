# 68: The mean of a property over an agent's known sellers

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 40
**SRS:** 7.3
**Test seams:** the module through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

Lengnick's households plan consumption from P_h, the mean price of their 7 known sellers (eq 11, p.108). This is a limited-information view: each household sees only the sellers it knows (ticket 40). Ticket 41 should not compute it, so that 41 stays independent of any one information rule.

Build an opt-in rule that writes, for each agent, the mean of a named property over its known sellers into a named property of the agent. It runs on a period (`every`, `at`). Ticket 41 reads the result.

- **Rounding** (protocol §8.7). Round the mean to the nearest whole unit. Break ties, possible when the number of sellers is even, by round half to even.
- An agent with no known sellers keeps its last value. It starts at a manifest value.

## Acceptance criteria

- [ ] Seven sellers at 10, 10, 10, 10, 10, 10, 11 give 10. Six sellers at 10, 10, 10, 11, 11, 11 (a mean of 10.5) give 10. At 11, 11, 11, 12, 12, 12 they give 12.
- [ ] An agent with no known sellers keeps its value.
- [ ] Reading only known sellers: changing an unknown seller's price changes nothing.
- [ ] Runs are deterministic. Without the rule, existing fixtures are unchanged.

## Decisions

1. Drafted by the Master on the economist's ruling (2026-12-20), on the user's request. The economist specified it (own ticket, blocked by 40, writes a property 41 reads, rounding stated) but has not re-read this text.

## Progress
