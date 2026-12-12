# 22: Run a scenario in the browser and chart its results

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 21
**SRS:** 18, 19.1, 22 (Phase 2, item 7, and the exit criterion), FR-27, FR-32, AC-15, AC-20
**ADRs:** 0001, new 0009
**Test seams:** the run controller and the summary-to-series functions, tested with Vitest; the built page, driven in Chromium by Playwright from `tests/browser/`.
**Test command:** `npm run test:ui`, then `npm run test:browser`

## Goal

From the editor, a person runs the manifest they are editing for a chosen number of days or years. The page stays responsive while it runs, and they watch basic results appear as charts. This completes item 7 and AC-15.

## Why now

Item 7 of Phase 2. With ticket 21 a scenario can be made and saved but not run. The Phase 2 exit criterion asks that a user can open either example, change it and run it without writing code.

## The idea

The run happens in a Web Worker that holds a `Run` from ticket 20. The worker steps in batches and posts each batch's summaries to the page. The page turns summaries into series and draws them with a chart library.

## Scope

### 1. Running

| Control | What it does |
|---|---|
| Run for N days, or N years using the calendar | Starts a fresh `Run` from the current manifest. Only allowed when `check` says ready. |
| Pause / Resume | Between batches |
| Stop | Ends the worker. The results so far stay on screen. |

The worker steps in batches small enough to post a progress update at least every 200 ms. A step error ends the run, shows the error with its tick, and keeps the results so far. Editing the manifest during a run does not change that run.

### 2. Results

- Line charts over ticks, built from the summaries:
  - living count per entity type
  - total stock per resource
  - for each numeric property, its sum or its mean (the person picks which)
- A table of the latest day's summary.
- Long runs are downsampled for drawing (min/max per pixel column), so a 50-year daily run draws quickly. The full summaries stay in memory.

### 3. The chart library (ADR 0009)

uPlot: small, fast on long time series, no runtime dependencies. ADR 0009 records the choice against Chart.js and hand-drawn SVG.

## Interface

New in `ui/`: the worker, the run controls, the results view. npm runtime dependency: `uplot`. ADR 0009. No Rust changes.

## Design limits

- No Rust changes.
- The page never computes economics: every figure comes from `Run::step` summaries.
- The main thread never runs the simulation.

## Out of scope

- Saving or comparing runs, experiments, multiple runs at once (Phase 5).
- Checkpoints in the browser, event or causal views.
- Exporting charts or data.

## Acceptance criteria

- [ ] In Chromium: open `first-village.json`, run 30 days, and the charts and table show day 30. The last summary equals the native summary for the same manifest.
- [ ] Open `growth-village.json`, change a parameter, and run 1 year. Charts show living households, money (a property sum) and prices (a property mean) changing over time.
- [ ] While a run is going, the page answers clicks (Playwright clicks Pause during a run and the run pauses).
- [ ] Stop ends the run and keeps its results. A step error shows its tick and message.
- [ ] Run is disabled while `check` refuses the manifest, and the refusal is shown.
- [ ] Vitest covers summary-to-series and downsampling, including a 50-year series (18,250 points) drawn under 100 ms.
- [ ] ADR 0009 exists. `npm run check` passes.

## Decisions

1. A chart library rather than hand-drawn charts (agreed with the user, 2026-12-12). uPlot, approved with the ticket (2026-12-12).
2. Runs go in a Web Worker.

## Progress
- Summaries become chart series: living per type, stock per resource, each property's sum or mean.
- Long series downsample to min/max per pixel column; 18,250 points in under 100 ms.
- A run length in days, or in years from the calendar's "year" period.
- The run controller asks the worker for one batch at a time until the run is done.
- A run pauses, resumes and stops between batches; Stop keeps the results so far.
- A step error fails the run with its tick and message and keeps the results; batches size themselves to about 100 ms.
- In the browser a run steps in a Web Worker; first-village for 30 days shows the native day-30 summary in the Latest summary table.
- Run is disabled while check refuses the model; years are offered only when the calendar has a year.
- Results chart living, stocks and property sums or means with uPlot, downsampled for drawing.
- Pause, Resume, Stop and a step error work in the browser (tests passed at once; kept as protection).
- Review fixes: every series keeps its spikes, batches size from worker step time, series grouped by kind, long runs not proxied, Resume after an end does nothing, Run for must be a whole number >= 1.
