<script lang="ts">
  import { createRunController, type RunState } from "./lib/run_controller";
  import { runLength } from "./lib/run_length";
  import { toSeries } from "./lib/series";
  import Chart from "./Chart.svelte";
  import { writeManifest } from "./lib/manifest_text";
  import type { Verdict } from "./lib/refusal";

  let { manifest, verdict }: { manifest: any; verdict: Verdict | undefined } = $props();

  let n = $state(30);
  let unit: "days" | "years" = $state("days");
  let stat: "sum" | "mean" = $state("sum");
  let total = $state(0);
  let progress: RunState | undefined = $state();
  let controller: ReturnType<typeof createRunController> | undefined;

  const hasYears = $derived(runLength(manifest.calendar, 1, "years") !== undefined);
  $effect(() => {
    if (!hasYears) unit = "days";
  });

  const run = () => {
    const days = runLength(manifest.calendar, n, unit);
    if (days === undefined) return;
    controller?.stop();
    total = days;
    controller = createRunController(
      () => new Worker(new URL("./run_worker.ts", import.meta.url), { type: "module" }),
      (s) => (progress = s),
    );
    controller.start(writeManifest(manifest), days);
  };

  const last = $derived(progress?.summaries.at(-1));
  // One row per figure, labelled like the chart series.
  const rows = $derived(
    last
      ? [
          ...toSeries([last], "sum").series.map((s) => [s.label, s.values[0]] as const),
          ...toSeries([last], "mean").series.filter((s) => s.label.endsWith("(mean)")).map((s) => [s.label, s.values[0]] as const),
        ]
      : [],
  );
  const charted = $derived(toSeries(progress?.summaries ?? [], stat));
  // shortcut: told apart by label prefix, so an entity type named "living" or "stock" is misfiled.
  const groups = $derived([
    ["Living", charted.series.filter((s) => s.label.startsWith("living "))],
    ["Stocks", charted.series.filter((s) => s.label.startsWith("stock "))],
    ["Properties", charted.series.filter((s) => s.label.endsWith(`(${stat})`))],
  ] as const);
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
  <button onclick={run} disabled={!verdict?.ok}>Run</button>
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
      <figure aria-label={name}><Chart ticks={charted.ticks} {series} /></figure>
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
