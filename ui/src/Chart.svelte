<script lang="ts">
  import uPlot from "uplot";
  import "uplot/dist/uPlot.min.css";
  import { downsample } from "./lib/downsample";
  import type { Series } from "./lib/series";

  let { ticks, series, range }: { ticks: number[]; series: Series[]; range?: [number, number] } = $props();

  const WIDTH = 600;
  const COLOURS = ["#1f77b4", "#d62728", "#2ca02c", "#9467bd", "#ff7f0e", "#8c564b", "#17becf", "#7f7f7f"];

  let el: HTMLDivElement;
  let plot: uPlot | undefined;
  let plotKey = "";
  // Read by uPlot on every autoscale, so the axis follows the shown series without a rebuild.
  let yRange: [number, number] | undefined;

  // Redraw with setData; rebuild only when the set of series changes.
  $effect(() => {
    yRange = range && (range[0] === range[1] ? [range[0] - 1, range[1] + 1] : range);
    const key = series.map((s) => s.label).join("|");
    const d = downsample(ticks, series.map((s) => s.values), WIDTH);
    const data = [d.ticks, ...d.values] as uPlot.AlignedData;
    if (plot && key === plotKey) return plot.setData(data);
    plot?.destroy();
    plotKey = key;
    plot = new uPlot(
      {
        width: WIDTH,
        height: 200,
        scales: { x: { time: false }, y: { range: (_u, min, max) => yRange ?? [min, max] } },
        series: [{}, ...series.map((s, i) => ({ label: s.label, stroke: COLOURS[i % COLOURS.length] }))],
      },
      data,
      el,
    );
  });

  $effect(() => () => plot?.destroy());
</script>

<div bind:this={el}></div>
