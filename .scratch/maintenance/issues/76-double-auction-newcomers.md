# 76: The double auction ignores newcomers

**Status:** ready-for-agent
**Level:** Critical (it changes who trades)
**Blocked by:** none
**SRS:** 7.3
**Test seams:** `double_auction` with `population` or `business` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

`double_auction` fixes its traders when it installs (`shortcut:` at `double_auction.rs:194`). With `population` or `business` creating traders of that type, newcomers never trade, and nothing says so. Include newcomers. Refusing at install cannot work: `double_auction` cannot know that a module installed later will create its type, and naming other modules would break kernel neutrality.

## Acceptance criteria

- [ ] A trader created after install, with valid limits, trades from the next session open. A newcomer whose limits do not parse stops the run with an error naming the entity. One that closes mid-session stops trading.
- [ ] Goods and money are conserved; runs are deterministic.
- [ ] The `shortcut:` at double_auction.rs:194 is removed.
- [ ] The Gode–Sunder fixtures (tickets 35, 36) are unchanged.

## Decisions

1. Raised by the reviewer's audit (2026-12-24), finding 4.
2. Triaged and approved by the economist on the user's delegation (2026-12-24). Level raised to Critical.

## Progress
- [x] A trader created after install with valid limits trades from the next period open (`double_auction_newcomers.rs`); limits are now parsed at each period open and the `shortcut:` is removed.
- [x] A newcomer whose limits do not parse stops the run with an error naming it; a trader that closes stops trading; babies made by `population` trade, conserving money, deterministically. These tests fail on the pre-ticket code (except closure, kept as protection).
