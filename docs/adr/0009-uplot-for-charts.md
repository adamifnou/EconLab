# Results charts use uPlot

The results view draws its charts with uPlot. A 50-year daily run produces 18,250 points per series, so the chart library has to be small and fast on long time series. uPlot has no runtime dependencies.

Chart.js was rejected. It is larger, and on long series it is slower because it draws through the canvas object model. Hand-drawn SVG was rejected as well. We would own the axes, scaling and hover behaviour ourselves, and SVG is slow with many points.

## Consequences

- uPlot becomes the second runtime dependency, after Svelte.
- Long runs are downsampled to min/max per pixel column before drawing.
- The full summaries stay in memory. Downsampling only changes what is drawn.
- Charts are drawn only from `Run::step` summaries. The UI never computes economics for a chart.
