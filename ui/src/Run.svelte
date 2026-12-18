<script lang="ts">
  import { createRunController, type RunState } from "./lib/run_controller";
  import { runLength } from "./lib/run_length";
  import { toSeries, yRange } from "./lib/series";
  import Chart from "./Chart.svelte";
  import { writeManifest } from "./lib/manifest_text";
  import type { Verdict } from "./lib/refusal";

  let { manifest, verdict }: { manifest: any; verdict: Verdict | undefined } = $props();

  let n = $state(30);
  let unit: "days" | "years" = $state("days");
  let stat: "sum" | "mean" = $state("sum");
  let total = $state(0);
  // raw: the summaries array is large and grows in place, so it must not be proxied
  let progress: RunState | undefined = $state.raw();
  let controller: ReturnType<typeof createRunController> | undefined;

  const hasYears = $derived(runLength(manifest.calendar, 1, "years") !== undefined);
  $effect(() => {
    if (!hasYears) unit = "days";
  });

  const validN = $derived(Number.isInteger(n) && n >= 1);

  const run = () => {
    if (!validN) return;
    const days = runLength(manifest.calendar, n, unit);
    if (days === undefined) return;
    controller?.stop();
    total = days;
    controller = createRunController(
      () => new Worker(new URL("./run_worker.ts", import.meta.url), { type: "module" }),
      (s) => (progress = { ...s }), // a new object each time, so the in-place array still triggers updates
    );
    controller.start(writeManifest(manifest), days);
  };

  const last = $derived(progress?.summaries.at(-1));
  // One row per figure, labelled like the chart series.
  const rows = $derived.by(() => {
    if (!last) return [];
    const sum = toSeries([last], "sum");
    const mean = toSeries([last], "mean");
    return [...sum.living, ...sum.stocks, ...sum.properties, ...mean.properties].map((s) => [s.label, s.values[0]] as const);
  });
  const charted = $derived(toSeries(progress?.summaries ?? [], stat));
  const groups = $derived([
    ["Living", charted.living],
    ["Stocks", charted.stocks],
    ["Properties", charted.properties],
  ] as const);
  let hidden = $state(new Set<string>());
  const toggle = (label: string) => {
    const next = new Set(hidden);
    if (!next.delete(label)) next.add(label);
    hidden = next;
  };
  const status = $derived.by(() => {
    if (!progress) return "";
    const day = last?.tick ?? 0;
    if (progress.status === "running") return `day ${day} of ${total}`;
    if (progress.status === "failed") return `failed after day ${progress.error?.tick ?? day}: ${progress.error?.message}`;
    return progress.status;
  });
</script>

<section aria-label="Run">
  <label>Run for <input type="number" min="1" bind:value={n} /></label>
  <label for="run-unit">Unit</label>
  <select id="run-unit" bind:value={unit}>
    <option value="days">days</option>
    <option value="years" disabled={!hasYears}>years</option>
  </select>
  <button onclick={run} disabled={!verdict?.ok || !validN}>Run</button>
  <button onclick={() => controller?.pause()}>Pause</button>
  <button onclick={() => controller?.resume()}>Resume</button>
  <button onclick={() => controller?.stop()}>Stop</button>
</section>

<section aria-label="Run status">{status}</section>

<section aria-label="Results">
  {#if last}
    <label for="property-stat">Property statistic</label>
    <select id="property-stat" bind:value={stat}>
      <option value="sum">sum</option>
      <option value="mean">mean</option>
    </select>
    {#each groups as [name, series]}
      {@const range = yRange(series, hidden)}
      <figure aria-label={name}>
        {#each series as s}
          <label><input type="checkbox" checked={!hidden.has(s.label)} onchange={() => toggle(s.label)} />{s.label}</label>
        {/each}
        <Chart ticks={charted.ticks} series={series.filter((s) => !hidden.has(s.label))} {range} />
        {#if range}<figcaption>y from {range[0]} to {range[1]}</figcaption>{/if}
      </figure>
    {/each}
    <table aria-label="Latest summary">
      <caption>Day {last.tick}</caption>
      <tbody>
        {#each rows as [label, value]}
          <tr><td>{label}</td><td>{String(value)}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>
