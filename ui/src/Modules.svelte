<script lang="ts">
  import { removeModule } from "./lib/edits";

  let { manifest = $bindable(), targets }: { manifest: any; targets: string[] } = $props();
</script>

<section aria-label="Modules">
  {#each manifest.modules as module, i}
    <!-- svelte-ignore a11y_role_supports_aria_props_implicit -- the browser test reads aria-invalid on the group -->
    <fieldset aria-invalid={targets.includes(`module:${i}`) ? "true" : undefined}>
      <legend>Module {module.id}</legend>
      <button onclick={() => removeModule(manifest, i)}>Remove module {module.id}</button>
    </fieldset>
  {/each}
</section>
