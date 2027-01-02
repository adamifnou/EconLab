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

## Part 2: the pre-registered run

Committed before any run; the pilot's outputs are not inspected.

- **Commit:** the build commit of part 1, hash recorded before running.
- **Scenarios:** base′ and credit (public owner), seeds 1–24, 10,800 days each, 30-day windows, with the probe. Base′ first, then credit, one at a time.
- **Timing pilot:** credit, seed 1, 360 days; only its time and the absence of errors are looked at. If the projected time for both scenarios is over 110 minutes, run seeds 1–12 instead (fallback registered now). Total under 2 hours (the user's rule until the build is done).
- **Validity, not findings.** Invalid if 44's check ever stops a run; if the probe's money, bread and capital identities are not 0 in every window; or if base′ does not reproduce `model.json`.
- **Statistics.** Per seed, the mean over years 10–30 (months 109–360). Paired difference credit − base′, mean over seeds with a 95% Student-t interval (df = n − 1). No end-of-run stocks or per-seed sign tests (path divergence, 46 decision 5).
- **Primary measures, direction only; no result is a pass or a fail.**
  - **H1, utilisation:** hours hired ÷ (8 × capital held by bakeries), summed over the period. Base was 4,220 / 5,381 = 0.78. Registered direction: **up**.
  - **H2, persistence:** monthly hunger per seed minus its own least-squares linear trend over months 109–360; autocorrelation r_k = Σ x_t·x_{t+k} / Σ x_t² at lags 1, 3, 6, 12 and 24; the same for unemployment. Base′ is recomputed with this method, because the flagship report's §4.3 values (0.09 / 0.17 / 0.15 / 0.11 / 0.06) come from no committed script. Registered direction: **up** at lags 1 and 12 (Delli Gatti et al. 2010).
  - "Up" if the interval's lower bound is above 0; "down" if its upper bound is below 0; otherwise "no detectable change".
- **Descriptive only:** hunger, unemployment, median wage and price; loans ÷ money stock, share of bakeries in arrears, granted ÷ asked, and whether capital room or collateral bound; interest and dividends per year, lender equity; closures per year and bakeries alive; stranded capital share at year 30, state money share and money Gini; months 1–12 of the collapse; the number of seeds in which no loan was ever granted (if credit never binds, the comparison is null by construction, and the report says so).

## Acceptance criteria

- [ ] **The starting money adds up.** Base′: `bank.issued` 450,000 against 450,000 held. Credit: owner 25,000 → after capitalisation owner 0, lender `destroyed` 25,000; held 450,000 = 475,000 − 25,000.
- [ ] **Base′ changes nothing.** Probe rows of base′ equal those of `model.json` at the same commit, seed 1, 360 days.
- [ ] **The credit variant works.** `growth_village_with_bank` at 1,000 people for 360 days: 44's check passes every tick, at least one loan is granted, every lender flow kind nets to 0, and each window the lender's equity = reserves + loans − deposits. Both owner options run.
- [ ] **Budget.** `--bank` against `--accounting`, one commit: median tick at most +5% at 10,000 and at 300,000 people, written to `docs/benchmarks/after-124.md`. Over budget returns the ticket to the user.
- [ ] **Manifests are pinned.** `make_model.py` regenerates both manifests byte-identically; hashes pinned as in 106.
- [ ] **AC-13 and kernel.** `growth_village`, `growth_village_with_accounting`, `model.json` and `check:fingerprint` unchanged byte for byte; kernel diff empty.
- [ ] **Registration** committed before any run; the runs done as registered, one at a time, within 2 hours; any seeds dropped reported.
- [ ] **Report** in `docs/research/`: H1 and H2 as up, down or no detectable change with intervals, the descriptive table, the validity checks, and the note on 122.
- [ ] The economist reviewer passes the report against the registration.
- [x] The user approves the criteria and seams.

## Progress

- [x] 1. `growth_village_with_bank(people)`: state-owned `lender`, capitalised from the state's 25,000; 1,000 people × 360 days lends, every flow nets to 0 each tick, equity = capital + saving each month (`crates/bench/tests/bank.rs`).
- [x] 2. `econlab-bench --bank`: runs `growth_village_with_bank`, writing `scale-bank.md`, `quick-bank.md` or `docs/benchmarks/phase-2-bank.md`.
- [x] 3. Flagship manifests: `make_model.py accounting|credit|credit=private` build from `model.json` (decision 9) and regenerate byte-identically; hashes pinned; starting money adds up (base′ 450,000 issued = held; credit 475,000 issued, 25,000 destroyed, 450,000 held); each runs 60 days. The private variant splits household 0 into its own group, so its draws differ from the public one's. (`crates/bench/tests/flagship_manifests.rs`)
- [x] 4. Protection (passed at once): base′ and `model.json`, seed 1, equal in every entity's status, properties and stocks at each month for 360 days; `growth_village_with_accounting(1,000)`'s manifest hash pinned at develop's value.
- [x] 5. Probe columns appended (loans, lent, interest, repaid, dividends_lender, equity, equity_check, in_arrears, resolve_paid, write_off_principal, write_off_arrears); `money_check` sums bank and lender. Research tooling with no test harness, verified by running: seed 1, 360 days, money/equity/bread/capital checks 0 in every row on credit and base′; base′ rows byte-identical to `model.json`'s. `asked` is not observable without changing `bank` (no event carries it), so granted = lent only.
- [x] 6. Review fix: `bank` is listed before `adjusting_prices`, so lending runs in `planning` before the labour market (it ran after it); servicing still before `business` in `settlement`. Tests check the process order, equity against events (interest + arrears paid at resolve − dividends − principal written off), and the private owner lending with every flow netting to 0. Credit manifest hashes re-pinned for this reason.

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

## Comments

**Economist, review of 109 (2027-01-01):** two outcomes that follow from 109's design, to expect in 124's results, not defects. (a) Capital paid in above `minimum_capital` returns to the owner at the first servicing; 124 sets `capital` = `minimum_capital`, so it does not arise. (b) With one revolving claim and a daily financing gap, each instalment is borrowed back the next day (repay 250 at tick 30, draw 259 at tick 31), so principal does not shrink while hiring holds.
