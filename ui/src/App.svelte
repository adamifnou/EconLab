<script lang="ts">
  import { check, engine_version, modules, tidy } from "./engine";
  import firstVillage from "../../examples/first-village.json?raw";
  import growthVillage from "../../examples/growth-village.json?raw";
  import { readManifest, writeManifest } from "./lib/manifest_text";
  import { newManifest } from "./lib/new_manifest";
  import { textToValue } from "./lib/values";
  import { refusalTargets, type Verdict } from "./lib/refusal";
  import Calendar from "./Calendar.svelte";
  import Categories from "./Categories.svelte";
  import EntityTypes from "./EntityTypes.svelte";
  import Modules from "./Modules.svelte";
  import Phases from "./Phases.svelte";
  import Resources from "./Resources.svelte";
  import StartingGroups from "./StartingGroups.svelte";

  let manifest: any = $state(newManifest(engine_version()));
  let verdict: Verdict | undefined = $state();
  const targets = $derived(verdict ? refusalTargets(verdict, manifest, modules) : []);

  // Debounced: the engine checks the text once typing pauses.
  $effect(() => {
    const text = writeManifest(manifest);
    const timer = setTimeout(() => (verdict = JSON.parse(check(text))), 150);
    return () => clearTimeout(timer);
  });

  // A whole number that does not parse leaves the model as it was.
  const setWhole = (field: "version" | "seed", text: string) => {
    const parsed = textToValue({ Integer: {} }, text);
    if ("value" in parsed) manifest[field] = parsed.value.Integer;
  };

  const examples: Record<string, string> = {
    "first-village.json": firstVillage,
    "growth-village.json": growthVillage,
  };

  // Only a file-stage refusal stops opening or saving; an economy refusal can still be fixed or kept.
  const fileRefusal = (text: string): Verdict | undefined => {
    const v: Verdict = JSON.parse(check(text));
    return !v.ok && v.stage === "file" ? v : undefined;
  };

  const open = (text: string) => {
    const refusal = fileRefusal(text);
    if (refusal) verdict = refusal;
    else manifest = readManifest(text);
  };

  const save = () => {
    const text = writeManifest(manifest);
    const refusal = fileRefusal(text);
    if (refusal) return (verdict = refusal);
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([tidy(text)], { type: "application/json" }));
    link.download = `${manifest.name}.json`;
    link.click();
    URL.revokeObjectURL(link.href);
  };
</script>

<h1>EconLab scenario editor</h1>

<section aria-label="File">
  <button onclick={() => (manifest = newManifest(engine_version()))}>New</button>
  <label for="open-example">Open example</label>
  <select id="open-example" onchange={(e) => { open(examples[e.currentTarget.value]); e.currentTarget.value = ""; }}>
      <option value="" selected></option>
      {#each Object.keys(examples) as file}<option value={file}>{file}</option>{/each}
  </select>
  <label>
    Open file
    <input type="file" accept=".json" onchange={async (e) => {
      const file = e.currentTarget.files?.[0];
      if (file) open(await file.text());
      e.currentTarget.value = "";
    }} />
  </label>
  <button onclick={save}>Save</button>
</section>

<section aria-label="Model">
  <p>Engine version {engine_version()}</p>
  <label>Name <input type="text" bind:value={manifest.name} /></label>
  <label>Version <input type="text" value={String(manifest.version)} oninput={(e) => setWhole("version", e.currentTarget.value)} /></label>
  <label>Seed <input type="text" value={String(manifest.seed)} oninput={(e) => setWhole("seed", e.currentTarget.value)} /></label>
</section>

<Modules bind:manifest {targets} />
<Categories bind:manifest />
<EntityTypes bind:manifest />
<Resources bind:manifest />
<StartingGroups bind:manifest />
<Calendar bind:manifest />
<Phases {manifest} />

<section aria-label="Check result">
  {#if !verdict}
    checking
  {:else if verdict.ok}
    ready to run
  {:else}
    {verdict.stage}: {verdict.message}
  {/if}
</section>
