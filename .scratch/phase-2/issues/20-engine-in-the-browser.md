# 20: The engine in the browser: catalogue, check, run, daily summary

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 19
**SRS:** 3.2, 15.1, 18 (browser execution), 22 (Phase 2, item 7), FR-27, AC-11, AC-15
**ADRs:** 0001, 0005, 0006, 0007
**Test seams:** the public interface of `econlab-model` (`describe_catalogue`, `Model::summary`), called natively from `crates/model/tests/`; the `econlab-wasm` exports, called in Chromium from `tests/browser/`.
**Test command:** `cargo test`, then `npm run test:browser`

## Goal

Everything the editor (ticket 21) and the results view (ticket 22) need from the engine is callable from JavaScript: what modules exist and what they take, whether a manifest is acceptable and why not, and a run that reports a small summary each day. The UI itself is not part of this ticket.

## Why now

Item 7 of Phase 2 (SRS 22) is a browser editor. Today the WebAssembly package exports only `engine_version()`. The editor needs a description of the catalogue to build its forms, the reason a manifest is refused (AC-11, AC-15), and figures to chart.

## The idea

The browser talks to the engine only in manifest text (ticket 19) and JSON. No Rust type crosses the boundary. The wasm crate stays a thin layer of bindings: the logic lives in `econlab-model`, where it is tested natively.

## Scope

### 1. The catalogue, described

`econlab_model::describe_catalogue(&[Module]) -> String` gives JSON for every module, in catalogue order: `id`, `version`, `categories`, `provides`, `requires`, `conflicts`, and its `parameters` with `name`, `value_type`, `default` and `unit`. Values and value types use the same JSON shapes as manifest files, so the editor reads one vocabulary. The `install` function is not described.

### 2. The daily summary

`Model::summary(&self) -> String` gives JSON for the world as it stands, built only from the kernel's generic view (SRS 3.2):

| Field | What it holds |
|---|---|
| `tick` | the current tick |
| `living` | per entity type, how many are living |
| `stocks` | per resource, the total held by living entities |
| `properties` | per entity type, for each whole-number or decimal property, the sum and the mean over living entities |

It names no mechanism. Money (ADR 0006) shows up as a property's sum and prices as a property's mean, because that is what the manifest declares, not because the summary knows about them. Whole-number sums use checked arithmetic. If a sum overflows, the field reads `null`, and it never panics.

### 3. The wasm exports

`econlab-wasm` depends on `econlab-mechanisms` for the catalogue and exports:

| Export | What it does |
|---|---|
| `catalogue() -> String` | `describe_catalogue(&econlab_mechanisms::catalogue())` |
| `check(text) -> String` | `{"ok": true}`, or `{"ok": false, "stage": "file" \| "economy", "message": ...}`. `file` is a `ManifestFileError` and `economy` is a `ManifestError` from `Model::start`. |
| `tidy(text) -> String` | `to_text(from_text(text))`, or the same `stage: file` refusal as `check`. It does not check the economy, so the editor can save a draft whose economy is not yet valid. |
| `Run::new(text)` | starts a model, or throws the `check` refusal as an error |
| `Run::step(days) -> String` | runs up to `days` ticks and returns a JSON list of one summary per tick. A step error stops the run, returns the summaries so far and sets `Run::error()`. |
| `Run::tick()`, `Run::error()` | the current tick, and the step error if there was one |

### 4. Browser test

A Playwright test loads the package in Chromium. It reads the catalogue, checks both files under `examples/` (each `ok`), checks a broken file (`stage: file`) and an invalid economy (`stage: economy`), and runs `first-village.json` for 30 days, comparing the last summary with the one the native test gives.

## Interface

New in `econlab-model`: `describe_catalogue`, `Model::summary`. New in `econlab-wasm`: `catalogue`, `check`, `tidy`, `Run`. `econlab-wasm` gains a dependency on `econlab-mechanisms`. Nothing in `econlab-kernel` or `econlab-mechanisms` changes.

## Design limits

- The kernel stays free of economic mechanisms (SRS 3.2). `npm run check:kernel-deps` still passes.
- No engine logic in `econlab-wasm`: every export is a call into `econlab-model` plus JSON.
- No new Rust dependency. `wasm-bindgen` and `serde_json` are already there.
- Whole numbers cross into JavaScript as JSON text, never as JS numbers, so nothing is rounded. Reading them losslessly is ticket 21's job.

## Out of scope

- Any UI (tickets 21 and 22).
- Running in a Web Worker (ticket 22).
- Checkpoints in the browser, saving runs, event history in the UI.
- Events in the summary.

## Acceptance criteria

- [ ] `describe_catalogue` lists every module in the mechanisms catalogue with its parameters, value types, defaults and units, in catalogue order.
- [ ] `Model::summary` for the Phase 1 village and `growth_village(100)` after 30 days gives the expected counts, stock totals and property sums and means. A test with a manifest built for it checks the numbers exactly.
- [ ] An overflowing sum reads `null` and does not panic.
- [ ] `check` returns `ok` for both example files, `stage: file` with the `ManifestFileError` message for broken text, and `stage: economy` with the `ManifestError` message for an invalid economy.
- [ ] `tidy` of an example file returns the file unchanged.
- [ ] In Chromium, `first-village.json` runs 30 days and its last summary equals the native one.
- [ ] The kernel depends on no economic mechanism.
- [ ] `npm run check` passes.

## Decisions

1. Item 7 is split into tickets 20 (engine API), 21 (editor) and 22 (run and results) (agreed with the user, 2026-12-12).
2. The summary is generic: living counts, stock totals, and property sums and means. No mechanism-specific figures.
3. `Run::tick()` returns a JS number, not JSON text: a `u64` would arrive as a BigInt, the tick is exact up to 2^53, and every summary also carries `tick` as JSON (review, 2026-12-12).
4. The step loop lives in `econlab-model` as `Model::step_days`, which drops each tick's events so a long browser run does not grow memory; `Run::step` only forwards to it (review, 2026-12-12).

## Progress

- [x] 1. `describe_catalogue` gives every module in manifest shapes (`crates/model/tests/catalogue.rs`).
- [x] 2. `Model::summary` gives tick, living counts, stock totals, and sums and means over living entities (`crates/model/tests/summary.rs`).
- [x] 3. An overflowing whole-number sum reads null without panicking (passed on arrival; kept as protection).
- [x] 4. The real catalogue, the Phase 1 village and growth_village(100) after 30 days, and `examples/first-village.json` at day 30 against `tests/fixtures/first-village-day-30.json` (passed on arrival; protection and shared fixture).
- [x] 5. wasm `catalogue()` and `check()` (stage `file` or `economy` with the error message), in Chromium (`tests/browser/engine.spec.js`).
- [x] 6. wasm `tidy()` and `Run` (`new`, `step`, `tick`, `error`); in Chromium 30 days of `first-village.json` end at the native summary. A step error mid-run is not provoked by any test.
- [x] 7. `Model::step_days` steps up to n days, drops events, stops at a step error (`crates/model/tests/days.rs`); `Run::step` forwards to it.
- [x] 8. Sums and means leave out null values; whole-number sums are exact in any order (review findings 5 and 6).
