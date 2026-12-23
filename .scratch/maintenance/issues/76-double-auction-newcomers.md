# 76: The double auction ignores newcomers

**Status:** needs-triage
**Level:** Standard
**Blocked by:** none
**SRS:** 7.3
**Test seams:** `double_auction` with `population` or `business` through `step_days` in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

`double_auction` fixes its traders when it installs (`shortcut:` at `double_auction.rs:194`). With `population` or `business` creating traders of that type, newcomers never trade, and nothing says so. Either include newcomers or refuse the combination at install.

## Acceptance criteria

- [ ] A trader created after install either trades, or the manifest is refused with a reason naming the type.
- [ ] The Gode–Sunder fixtures (tickets 35, 36) are unchanged.

## Decisions

1. Raised by the reviewer's audit (2026-12-24), finding 4.

## Progress
