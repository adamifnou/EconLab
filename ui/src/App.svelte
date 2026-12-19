<script lang="ts">
  import { check, describe, engine_version, modules, tidy } from "./engine";
  import firstVillage from "../../examples/first-village.json?raw";
  import growthVillage from "../../examples/growth-village.json?raw";
  import wheatVillage from "../../examples/wheat-village.json?raw";
  import { readManifest, writeManifest } from "./lib/manifest_text";
  import { newManifest } from "./lib/new_manifest";
  import { refusalTargets, type Verdict } from "./lib/refusal";
  import Calendar from "./Calendar.svelte";
  import Categories from "./Categories.svelte";
  import EntityTypes from "./EntityTypes.svelte";
  import Modules from "./Modules.svelte";
  import ValueInput from "./ValueInput.svelte";
  import Phases from "./Phases.svelte";
  import Resources from "./Resources.svelte";
  import Run from "./Run.svelte";
  import StartingGroups from "./StartingGroups.svelte";

  let manifest: any = $state(newManifest(engine_version()));
  let verdict: Verdict | undefined = $state();
  let description = $state("");
  let busy = $state(true);
  let timer: ReturnType<typeof setTimeout>;
  // Highlights come from the verdict alone: it is dropped on every change, so it always matches the manifest.
  const targets = $derived(verdict ? refusalTargets(verdict, manifest, modules) : []);
  const whole = { Integer: { min: null, max: null } };

  // Debounced: on each change the old verdict goes and the engine checks once typing pauses.
  $effect(() => {
    const text = writeManifest(manifest);
    busy = true;
    verdict = undefined;
    description = "";
    timer = setTimeout(() => {
      verdict = JSON.parse(check(text));
      description = verdict?.ok ? describe(text) : "";
      busy = false;
    }, 150);
    return () => clearTimeout(timer);
  });

  // A refusal from Open or Save is shown at once and cancels any pending check.
  const show = (refusal: Verdict) => {
    clearTimeout(timer);
    busy = false;
    verdict = refusal;
  };

  const examples: Record<string, string> = {
    "first-village.json": firstVillage,
    "growth-village.json": growthVillage,
    "wheat-village.json": wheatVillage,
  };

  // Only a file-stage refusal stops opening or saving; an economy refusal can still be fixed or kept.
  const fileRefusal = (text: string): Verdict | undefined => {
    const v: Verdict = JSON.parse(check(text));
    return !v.ok && v.stage === "file" ? v : undefined;
  };

  const open = (text: string) => {
    const refusal = fileRefusal(text);
    if (refusal) show(refusal);
    else manifest = readManifest(text);
  };

  const download = (content: string, type: string, name: string) => {
    const link = document.createElement("a");
    const url = URL.createObjectURL(new Blob([content], { type }));
    link.href = url;
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 0);
  };

  const save = () => {
    const text = writeManifest(manifest);
    const refusal = fileRefusal(text);
    if (refusal) return show(refusal);
    download(tidy(text), "application/json", `${manifest.name}.json`);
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

<!-- svelte-ignore a11y_role_supports_aria_props_implicit -- the browser test reads aria-invalid on the section -->
<section aria-label="Model" aria-invalid={targets.includes("model") ? "true" : undefined}>
  <p>Engine version {engine_version()}</p>
  <label>Name <input type="text" bind:value={manifest.name} /></label>
  <ValueInput label="Version" type={whole} value={{ Integer: manifest.version }} onchange={(v) => (manifest.version = v.Integer)} />
  <ValueInput label="Seed" type={whole} value={{ Integer: manifest.seed }} onchange={(v) => (manifest.seed = v.Integer)} />
</section>

<Modules bind:manifest {targets} />
<Categories bind:manifest {targets} />
<EntityTypes bind:manifest />
<Resources bind:manifest />
<StartingGroups bind:manifest />
<Calendar bind:manifest />
<Phases {manifest} />

<section aria-label="Check result" aria-busy={busy ? "true" : undefined}>
  {#if !verdict}
    checking
  {:else if verdict.ok}
    ready to run
  {:else}
    {verdict.stage}: {verdict.message}
  {/if}
</section>

<section aria-label="Description">
  <button onclick={() => download(description, "text/markdown", `${manifest.name}.md`)} disabled={!description}>Save description</button>
  <pre>{description}</pre>
</section>

<Run {manifest} {verdict} />
