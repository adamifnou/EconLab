# Phase 2 exit

This records how Phase 2 meets its exit criterion (SRS 22) and the acceptance criteria it covers. Each claim names the ticket and the test, benchmark or file that proves it. Where a claim is only partly met, the row says so.

Tickets are in `.scratch/phase-2/issues/`. Test paths are relative to the repository root.

## 1. Exit criterion and the Phase 2 items

**Exit criterion (SRS 22):** two materially different economic configurations, each saved as a file, run through the same kernel without changing core engine code; a user can open either in the editor, change it and run it; one of them runs for 50 years with a changing population, businesses, prices and money supply.

| Item | Ticket | Proof |
|---|---|---|
| 1. Money issued by institutions | 13 | `crates/mechanisms/tests/issued_money*.rs`, `crates/mechanisms/tests/issued_money_village.rs` |
| 2. Adjusting prices and wages | 14 | `crates/mechanisms/tests/adjusting_prices*.rs` |
| 3. Population, monthly or yearly | 15 | `crates/mechanisms/tests/population*.rs` (e.g. `population_chances.rs`, `population_village.rs`) |
| 4. Business lifecycle, without debts | 16 | `crates/mechanisms/tests/business*.rs`; `crates/bench/tests/churn.rs` |
| 5. Long runs and the benchmark | 17, 18 | `crates/mechanisms/tests/long_runs.rs`; `crates/bench/tests/memory.rs`; `docs/benchmarks/phase-2.md` |
| 6. Saving and loading manifests as files | 19 | `crates/model/tests/manifest_file.rs`; `crates/bench/tests/manifest_files.rs` |
| 7. Scenario editor in the browser | 20, 21, 22 | `tests/browser/editor.spec.js`, `tests/browser/run.spec.js`, `tests/browser/engine.spec.js`; `ui/src/lib/*.test.ts` |

**Implement bullets**

| Bullet | Ticket | Proof |
|---|---|---|
| Additional agent behaviours | 25 | `crates/mechanisms/tests/random_need.rs`; `crates/mechanisms/tests/per_agent.rs` |
| Additional production functions | 24 | `crates/mechanisms/tests/materials_recipe.rs` |
| Additional allocation mechanisms | 08 (Phase 1), 14, 24 | `crates/mechanisms/tests/allocation.rs`; `crates/mechanisms/tests/market.rs` |
| Basic declarative rules | 26 | `crates/model/tests/rules.rs`; `crates/mechanisms/tests/rules_on_money.rs` |

**Exit criterion, in parts**

- *Two configurations saved as files, run through the same kernel:* `examples/growth-village.json` and `examples/wheat-village.json` (and `varied-village.json`) are checked and run by `crates/bench/tests/manifest_files.rs`, `crates/bench/tests/varied_village.rs` and `crates/bench/tests/wheat_village.rs`. The editor runs them in `tests/browser/run.spec.js`.
- *Opened, changed and run in the editor:* `tests/browser/run.spec.js` (growth-village test, and "a year of wheat-village is changed, checked and run to the end"), ticket 22.
- *One runs for 50 years:* not a test. The 50-year run is the Decades table in `docs/benchmarks/phase-2.md`, produced by `crates/bench/src/report.rs` (`run_decades`). It is `growth_village(10000)`, built in code by `crates/bench/src/scenario.rs`. It is **not** `examples/growth-village.json`: the file has 1,000 people and the same parameters by inspection (seed 18, same age table, business and price and wage steps), but it was not run for 50 years, and the bench manifest is generated, not the file. Population, businesses, prices and money all change in that run. The 50-year figures are on 10,000 people; the run reports 18,000 daily ticks (50 years of 360 ticks).

## 2. Acceptance criteria AC-06 to AC-09 and AC-14 to AC-20

| AC | Result | Ticket | Proof |
|---|---|---|---|
| AC-06 Configurable behaviour | Met: `subsistence` and `random_need` both run through the same allocation | 25 | `crates/mechanisms/tests/random_need.rs` |
| AC-07 Configurable production | Met: `recipe` and `materials_recipe` | 24 | `crates/mechanisms/tests/materials_recipe.rs` |
| AC-08 Configurable allocation | Met: `administrative_allocation`, `posted_prices` and `adjusting_prices` | 08, 14 | `crates/mechanisms/tests/allocation.rs`, `market.rs` |
| AC-09 Rule execution | Met: rules read the world from before the phase, commit together, and roll back on failure | 26 | `crates/model/tests/rules.rs` |
| AC-14 Manifest files | Met: a saved and reloaded manifest is identical and runs identically; malformed files are refused with a reason | 19 | `crates/model/tests/manifest_file.rs`, `crates/model/tests/checkpoints.rs`, `crates/bench/tests/manifest_files.rs` |
| AC-15 Configuration without code | Met: examples open, change, save byte-for-byte, reopen and run in the browser; a refused scenario shows why | 21, 22, 28 | `tests/browser/editor.spec.js`, `tests/browser/run.spec.js` |
| AC-16 Issued money | Met: only the authorised institution changes money; the total equals issued minus destroyed | 13 | `crates/mechanisms/tests/issued_money.rs`, `issued_money_guard.rs` |
| AC-17 Adjusting prices | Met: prices and wages move with shortage and surplus, with no edits during the run | 14 | `crates/mechanisms/tests/adjusting_prices_village.rs` |
| AC-18 Population | Partly met: births and deaths follow the manifest rates and nothing the dead held is lost. **Migration is not implemented** (ticket 15 deferred it, with death from hunger), so the "births, deaths and migration" wording is not fully met. | 15 | `crates/mechanisms/tests/population_chances.rs`, `population_village.rs`; Decades table |
| AC-19 Business lifecycle | Partly met: businesses open, grow, shrink and close, and what they hold passes on. **Debts do not exist, so bankruptcy is not met;** debts come in Phase 3 (ticket 44). | 16 | `crates/mechanisms/tests/business_run.rs`, `business_village.rs`; `crates/bench/tests/churn.rs` |
| AC-20 Decades | Met on the benchmark: 50 years at 10,000 people took 463 s against the 3,600 s target, and memory stayed within its bound. These are measurements on one machine, not capacities. | 17, 18 | `crates/bench/tests/memory.rs`; `docs/benchmarks/phase-2.md` (AC-20 verdict) |

## 3. The third example: `wheat-village`

`examples/wheat-village.json` ("wheat village") uses:

- `materials_recipe`: bakeries turn labour and wheat into bread. Nothing replenishes wheat.
- `random_need` in place of `subsistence`, with each household's `reserve_own` and `need_swing` read per agent.
- Ranges: `need_swing`, `reserve_own`, `wage_change_own` (households) and `price_change_own` (bakeries) are drawn per agent with `Between`.
- Per-agent price and wage steps through `adjusting_prices` (`wage_change_own`, `price_change_own`).
- Spread references: person `home` spread over the 300 households.
- One rule, `hungry-hours` (policy phase): when a household's `unmet` is above 0, its `hours` become at least 10. It reads only its own property and changes a mutable, non-money property.

Proof: `crates/bench/tests/wheat_village.rs` (canonical form, 360 days, money unchanged, wheat never rises, the rule matched and was honoured, per-agent draws differ), and `tests/browser/run.spec.js` ("a year of wheat-village is changed, checked and run to the end").

**Observations** (from one run; seed 7 as in the file; not tuned): 300 people in 300 households, 10 bakeries, 20,000 starting wheat (2,000 each), money 45,000 in bakeries.

- Nothing replenishes wheat, so this is a depletion economy.
- Wheat ran out on day 52. Bread stock was 1,687 that day, 852 on day 55, and 0 from day 59.
- Before the wheat ran out, mean daily unmet need was 544.9, against about 900 needed a day. Bakeries held bread while households went short.
- From day 59 on, no bread exists, so unmet need equals need (about 900 a day). Wages stop and prices freeze, because there are no sales. By day 75 all 45,000 money sits with households; when one household ended later in the year, its money passed on, as the population module requires.
- Population rose from 300 to 307 over the year. Population does not respond to hunger, so a year without food kills no one.
- The rule matched 102,743 household-days. It cannot help once wheat is gone.

## 4. Reproducibility record (SRS 17.1)

| Item | Value |
|---|---|
| Commit | `7e73099` (feature/27-close-phase-2), with the browser test in `5d9d10a` |
| Engine version | `econlab-kernel` 0.1.0 (`crates/kernel/Cargo.toml`); manifests record `"engine": "0.1.0"` |
| Toolchain | Rust 1.100.1 (`rust-toolchain.toml`); Node v26.15.0 (`.github/workflows/check.yml`) |
| Module versions | recorded in each manifest; catalogue: subsistence 2, random_need 1, recipe 1, materials_recipe 1, administrative_allocation 2, posted_prices 1, adjusting_prices 1, fixed_money 1, issued_money 1, population 1, business 1 |
| Environment 1 | macOS 15.7.5 on Apple M2: native runs, WebAssembly runs in Playwright's Chromium, and the benchmark |
| Environment 2 | GitHub Actions `ubuntu-24.04` (`.github/workflows/check.yml`): native `npm run check` |

CI was red from ticket 21 until this ticket. `check:ui` ran before the wasm package was built, so `ui/src/engine.ts` could not find it; `package.json` now builds wasm before `check:ui`. That failure hid a second one: the ticket 22 chart-timing test took 108 ms against its 100 ms bar on the Linux runner. It now takes the fastest of 3 runs, with the bar unchanged (the user's decision). The full `npm run check` then passed on Linux at commit `a5b6586`: https://github.com/adamifnou/EconLab/actions/runs/50393108778 On 2026-12-19 the user raised the bar to 250 ms, after the test failed again on the runner at 110 ms.

SRS 17.1 items, as recorded today:

- **Recorded in the file or checkpoint:** the initial state (groups in the manifest), the model manifest, the engine version and module versions (both in the manifest), and the random state (a saved model carries on with the same random numbers, `crates/model/tests/checkpoints.rs`).
- **Not recorded in the file:** the PRNG algorithm (SipHash, ADR 0004), entity ordering (by identifier), and the numeric mode (exact `i64`). These are documented, not written into the saved file.
- **External inputs:** none; none are recorded.

## 5. Known limitations

From `docs/research/2026-12-18-econlab-assessment.md` §4.3 (12 bullets) and W1–W5 in `.scratch/smarter-agents/spec.md`:

| Limitation | Addressed by |
|---|---|
| Zero-intelligence agents (W4): households have fixed hours, one good, no saving decision | Ticket 41 (household spending) covers part; hours choice and several goods have no ticket yet |
| Every buyer sees every price (W2) | Ticket 40 (search) |
| Prices move by a fixed step every day (W3) | Ticket 39 (inaction band) and 38 |
| Rounding of price steps | No ticket found |
| No expectations or memory (W3) | Tickets 38, 39 |
| Reference economies not plausible | Ticket 42 (pattern report); validation tickets 34–37, 43 |
| "Exact" covers less than it suggests (no balance sheets, debt) | Ticket 44 (Phase 3) |
| Scale is moderate | No ticket found |
| Weak coupling of random numbers after divergence | No ticket found |
| Barrier for economists (Rust needed; rules not built) | Ticket 26 (rules) and 28 (guide) are done here; visual rule builder and institution editor in Phases 4 and 5 |
| Neutrality of the taxonomy | No ticket found |
| No validation | Validation tickets 32–37 and 43 (`.scratch/validation/issues/`) |
| W1 agents are copies | Ticket 25 (done); ticket 30 (newcomers draw their settings) |
| W5 rules see only their own entity | No ticket found |

Added here:

- **Population ignores hunger.** `population` does not respond to unmet need, so a year with no food kills no one. Ticket 15 deferred death from hunger; no ticket yet.
- **Wheat cannot be traded between producers.** `docs/creating-worlds.md` lists this under "What isn't possible yet". No ticket yet.

## 6. Still missing

- AC-18 migration: not implemented (partial).
- AC-19 bankruptcy: needs debts, Phase 3 (partial).
- The 50-year run is a benchmark in code, not `examples/growth-village.json`, and it is at 10,000 people. The file itself has not been run for 50 years.
- The browser run of wheat-village checks "done" and "Day 360" only, not the daily physical and financial checks; the native test does those, and the browser runs the same engine compiled to WebAssembly.
- Known limitations above that have no ticket.
