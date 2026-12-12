<script lang="ts">
  import { uniqueName } from "./lib/edits";
  import ValueInput from "./ValueInput.svelte";

  let { manifest = $bindable() }: { manifest: any } = $props();
  const whole = { Integer: { min: null, max: null } };
</script>

<section aria-label="Calendar">
  <label>Calendar unit <input type="text" bind:value={manifest.calendar.unit} /></label>
  <button onclick={() => manifest.calendar.periods.push({ name: uniqueName(manifest.calendar.periods, "period"), ticks: 1n })}>Add period</button>
  {#each manifest.calendar.periods as period, i}
    <div>
      <label>Period name <input type="text" bind:value={period.name} /></label>
      <ValueInput label="Length" type={whole} value={{ Integer: period.ticks }} onchange={(v) => (period.ticks = v.Integer)} />
      <button onclick={() => manifest.calendar.periods.splice(i, 1)}>Remove period {period.name}</button>
    </div>
  {/each}
</section>
