# 116: A new business prices at what its founder expects

**Status:** resolved
**Level:** Critical
**Blocked by:** none
**SRS:** 4.3, 8.5
**Test seams:** `business` unit tests in `crates/mechanisms/tests/`
**Test command:** `cargo test`

## Goal

A founded business gets only `owner` set (`crates/mechanisms/src/business.rs:335`), so it opens at the type's default price of 1. On ticket 114's plan branch, seed 18, 226 of 229 bakeries were priced at 5 or less at day 360. They pull the unweighted `mean_price` down to 4, households overplan, and the run stops at 2^20 goods. Add an optional `business` parameter `entry_price`: a property of the founder whose value becomes the new business's price.

## Acceptance criteria

- [x] With `entry_price` set, a new business's price equals its founder's value of that property. Example: founder `mean_price` 187 gives price 187. (This fixes the defect itself.)
- [x] A founder whose `entry_price` value is 0 or less does not found that period and keeps its money. (The founder decides from its own information only, `business.rs:65`. A fallback to all sellers' prices would give it global information.)
- [x] Money and goods are conserved when founding happens and when it is skipped.
- [x] Without `entry_price`, every existing model behaves identically: pinned fixtures and experiment tests are unchanged. (Other models keep docking.)
- [x] The module description (inputs, information, rule) states the new parameter and the skip rule.

## Decisions

1. Agreed by two economists after two debate rounds (2026-12-30), and approved by the user. Dropped from the first draft: an `entry_wage` parameter, a stake rule and a "5% of bakeries with capital 0" test. Capital is not a production input, because the recipe uses only labour. And `pay()` returns any money above hiring × `keep_per_hour` (3,000) the next day, so a larger stake cannot be kept.
2. A possible follow-up is ticket 121 (new households have no price expectation for their first month).

## Progress
- [x] With `entry_price` set, a new business opens at its founder's value of that property (`business_entry_price.rs`). Generated model docs list `entry_price = null`.
- [x] A founder whose `entry_price` value is 0 or less does not found and keeps its money; total money unchanged.
- [x] With `entry_price` set, `business` refuses to install if the owner's property is not a whole number or the producer lacks a changeable whole `price`.
- [x] The module description states `entry_price`, the founder's own information and the skip rule; generated model docs regenerated.
- [x] Review (reviewer, economist): no blocking findings. Follow-ups: total money checked on founding, optional owner property refused, `check::changeable_whole`, founder-information wording. Left open: a producer `price` whose bounds exclude the founder's value stops the run at founding instead of refusing at install (no current model has such bounds).
- [x] Fresh QA verify passed; CI fingerprint green on 111225b.
