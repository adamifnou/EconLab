# 124: Credit in the flagship village

**Status:** ready-for-agent
**Level:** Critical (changes the flagship manifest and a published comparison)
**Blocked by:** 109, 123, 110
**SRS:** 6.4, 17.1, 17.3, AC-13
**Test seams:**
- `crates/bench/tests/scenario.rs` and `accounting.rs`, with a new `growth_village_with_bank`
- `econlab-bench --bank`
- `docs/research/2026-12-19-flagship/make_model.py` with a `credit` option (and an `owner` choice), and a pinned-hash test in the style of 106
- the probe's new columns

**Test command:** `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p econlab-bench --test scenario`; before merge, `npm run check`. The run (part 2) is a heavy job: one scenario at a time.

## Goal

Build the credit variant of the flagship village, then run a pre-registered comparison against the same village without credit. One ticket (the user, 2027-01-01): the build is reviewed first; the registration is committed before the first run.

- `growth_village` gains a credit variant whose bank type is named `lender`, since `bank` is already its `issued_money` issuer.
- The lender's owner is a manifest choice: the state (a public bank) or a household (a private bank).
- A `--bank` benchmark budget, the two flagship manifests and the probe columns the run needs.
- The run reports closures and stranded capital; buyers borrowing for capital purchases stays 122's question (109's credit funds wages only).

## Part 1: build

- **`growth_village_with_bank(people)`:** `growth_village_with_accounting` plus `lender`, with `issuer` = "bank,lender" and the state as owner.
- **Flagship manifests:**
  - `model-accounting.json` (base′): `model.json` plus `accounting`, with `bank.issued` starting at 450,000 (bakeries hold 10 × 45,000; at 0 the first tick-end check would stop, naming `money`).
  - `model-credit.json`: base′ plus `lender`, 110's resolution and 123's collateral. The owner starts with 25,000 and `bank.issued` at 475,000. After capitalisation the owner holds 0 and the lender's `destroyed` is 25,000, so 450,000 circulates, as in base′.
  - An owner option: `public` (the state, default of the study) or `private` (a household). With a private owner who dies, no dividend is paid (109) and equity piles up, raising lending capacity; the report must say so if used.
- **Lender parameters** (exogenous, stated as such): year 360, `rate_bp` 500, `capital_bp` 800, `repay_bp` 2,500, servicing every 30 days, `ltv_bp` 5,000, `capital` = `minimum_capital` = 25,000 (loans up to floor(25,000 × 10,000 / 800) = 312,500, about the week-one shortfall of 279,000). `per` = `keep_per_hour` (75), so no borrowed money is paid out as dividends. Lending runs in `planning` before the labour market; servicing runs before `business` in their shared phase.
- **Probe columns:** loans outstanding, amounts lent, interest, repaid and dividends, lender equity, bakeries in arrears, amounts asked and granted, and 110's credit flows.
- **`asked` (decision 11):** `bank` gains an optional `asked` parameter naming a whole-number borrower property. With it, at each lending tick the bank writes every active borrower's request, max(0, `wants` × `per` − money), before the arrears, collateral and capital-room limits, including on ticks with no room. Without it nothing changes. The village and the credit manifests use it (bakery property `asked`).

## Part 2: moved to 129

The pre-registered run moved to `129-credit-comparison-in-the-flagship.md` (decision 10).

## Acceptance criteria

- [ ] **The starting money adds up.** Base′: `bank.issued` 450,000 against 450,000 held. Credit: owner 25,000 → after capitalisation owner 0, lender `destroyed` 25,000; held 450,000 = 475,000 − 25,000.
- [ ] **Base′ changes nothing.** Probe rows of base′ equal those of `model.json` at the same commit, seed 1, 360 days.
- [ ] **The credit variant works.** `growth_village_with_bank` at 1,000 people for 360 days: 44's check passes every tick, at least one loan is granted, every lender flow kind nets to 0, and each window the lender's equity = reserves + loans − deposits. Both owner options run.
- [x] **Budget.** `--bank` against `--accounting`, one commit: median tick at most +5% at 10,000 and at 300,000 people, written to `docs/benchmarks/after-124.md`. Over budget returns the ticket to the user.
- [ ] **Manifests are pinned.** `make_model.py` regenerates both manifests byte-identically; hashes pinned as in 106.
- [ ] **AC-13 and kernel.** `growth_village`, `growth_village_with_accounting`, `model.json` and `check:fingerprint` unchanged byte for byte; kernel diff empty.
- [x] **Asked is recorded.** With `asked` set, each active borrower's property holds its request at every lending tick, also when the bank has no room or the borrower is in arrears or at its collateral limit; without it, behaviour and events are unchanged. The probe reports asked and granted.
- ~~Registration, report, economist pass on the report~~: moved to 129 (decision 10).
- [x] The user approves the criteria and seams.

## Progress

- [x] 1. `growth_village_with_bank(people)`: state-owned `lender`, capitalised from the state's 25,000; 1,000 people × 360 days lends, every flow nets to 0 each tick, equity = capital + saving each month (`crates/bench/tests/bank.rs`).
- [x] 2. `econlab-bench --bank`: runs `growth_village_with_bank`, writing `scale-bank.md`, `quick-bank.md` or `docs/benchmarks/phase-2-bank.md`.
- [x] 3. Flagship manifests: `make_model.py accounting|credit|credit=private` build from `model.json` (decision 9) and regenerate byte-identically; hashes pinned; starting money adds up (base′ 450,000 issued = held; credit 475,000 issued, 25,000 destroyed, 450,000 held); each runs 60 days. The private variant splits household 0 into its own group, so its draws differ from the public one's. (`crates/bench/tests/flagship_manifests.rs`)
- [x] 4. Protection (passed at once): base′ and `model.json`, seed 1, equal in every entity's status, properties and stocks at each month for 360 days; `growth_village_with_accounting(1,000)`'s manifest hash pinned at develop's value.
- [x] 5. Probe columns appended (loans, lent, interest, repaid, dividends_lender, equity, equity_check, in_arrears, resolve_paid, write_off_principal, write_off_arrears); `money_check` sums bank and lender. Research tooling with no test harness, verified by running: seed 1, 360 days, money/equity/bread/capital checks 0 in every row on credit and base′; base′ rows byte-identical to `model.json`'s. `asked` was not observable then; item 7 adds it.
- [x] 6. Review fix: `bank` is listed before `adjusting_prices`, so lending runs in `planning` before the labour market (it ran after it); servicing still before `business` in `settlement`. Tests check the process order, equity against events (interest + arrears paid at resolve − dividends − principal written off), and the private owner lending with every flow netting to 0. Credit manifest hashes re-pinned for this reason.
- [x] 7. `asked` (decision 11): optional `bank` parameter; each lending tick the bank writes every active borrower's request before any limit, also with no room, in one `ask` transaction when a value changes; `ask` is declared only with `asked`. The village and both credit manifests use it (hashes re-pinned for this reason); the probe's `asked` column sums the requests over each window, so granted ÷ asked = `lent` ÷ `asked` (`crates/mechanisms/tests/bank_asked.rs`).
- [x] 8. Review of `asked` (reviewer, economist): no blocking findings. Probe's `asked` now counts requests at lending time, including bakeries that close later that tick; stray benchmark outputs removed from the branch. Budget at 03e8653: −4.4% at 10,000 and +2.6% at 300,000 (`docs/benchmarks/after-124.md`).

## Decisions

1. **Economist triage on the user's delegation (2027-01-01).**
2. **The user (2027-01-01):** one ticket, not split into build and run.
3. **The user (2027-01-01):** the lender's owner is a parameter: public (the state) or private (a household).
4. **The user (2027-01-01):** `rate_bp` 500 in the village.
5. **The user (2027-01-01):** `per` = `keep_per_hour`.
6. **The user (2027-01-01):** 24 seeds × 30 years, registered fallback to 12 seeds.
7. **The user (2027-01-01):** the goal reads "reports closures and stranded capital"; 122 keeps the capital-purchase question.
8. **The user (2027-01-01):** criteria and seams approved; ready-for-agent.
9. **Master (2027-01-02):** `make_model.py base` no longer reproduces the committed `model.json`, because `examples/varied-village.json` changed after it (114 and later). So the new modes build from the committed `model.json`, not from the example, and base′ is exactly `model.json` plus `accounting`. `model.json` itself is protected by its pinned hash, not by regeneration.

10. **The user (2027-01-02):** split. 124 delivers the build; the registered run moves to 129, blocked until the bank can survive the first-year collapse. Reason (economist, review of the build): in the flagship village bakeries close only at 0 money and collateral is never seized, so the lender's first-year losses (about 230,000 of 312,500 lent, seed 1) leave its equity near −213,000 and it never lends again; the registered comparison would measure a year-1 money injection plus a dead bank. Seed 1's first 360 days of credit outcomes were seen in build verification before any registration; 129 must say so.
11. **The user (2027-01-02):** record `asked` in the bank, in this ticket, so granted ÷ asked can be computed.

## Comments

**Economist, review of 109 (2027-01-01):** two outcomes that follow from 109's design, to expect in 124's results, not defects. (a) Capital paid in above `minimum_capital` returns to the owner at the first servicing; 124 sets `capital` = `minimum_capital`, so it does not arise. (b) With one revolving claim and a daily financing gap, each instalment is borrowed back the next day (repay 250 at tick 30, draw 259 at tick 31), so principal does not shrink while hiring holds.
