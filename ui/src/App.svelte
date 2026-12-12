<script lang="ts">
  import { check, engine_version } from "./engine";
  import { writeManifest } from "./lib/manifest_text";
  import { newManifest } from "./lib/new_manifest";
  import { textToValue } from "./lib/values";
  import type { Verdict } from "./lib/refusal";

  let manifest: any = $state(newManifest(engine_version()));
  let verdict: Verdict | undefined = $state();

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
</script>

<h1>EconLab scenario editor</h1>

<section aria-label="Model">
  <p>Engine version {engine_version()}</p>
  <label>Name <input type="text" bind:value={manifest.name} /></label>
  <label>Version <input type="text" value={String(manifest.version)} oninput={(e) => setWhole("version", e.currentTarget.value)} /></label>
  <label>Seed <input type="text" value={String(manifest.seed)} oninput={(e) => setWhole("seed", e.currentTarget.value)} /></label>
</section>

<section aria-label="Check result">
  {#if !verdict}
    checking
  {:else if verdict.ok}
    ready to run
  {:else}
    {verdict.stage}: {verdict.message}
  {/if}
</section>
