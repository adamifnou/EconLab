<script lang="ts">
  import { blankResource, uniqueName } from "./lib/edits";

  let { manifest = $bindable() }: { manifest: any } = $props();
  const uid = $props.id();
</script>

<section aria-label="Resources">
  <button onclick={() => manifest.resources.push(blankResource(uniqueName(manifest.resources, "resource")))}>Add resource</button>
  {#each manifest.resources as resource, i}
    <fieldset>
      <legend>Resource {resource.name}</legend>
      <label>Resource name <input type="text" bind:value={resource.name} /></label>
      <label>Unit <input type="text" bind:value={resource.unit} /></label>
      <label for="{uid}-{i}">Nature</label>
      <select id="{uid}-{i}" bind:value={resource.nature}>
        {#each ["Consumable", "Durable", "Renewable"] as nature}<option value={nature}>{nature}</option>{/each}
      </select>
      <label><input type="checkbox" bind:checked={resource.storable} /> Storable</label>
      <label><input type="checkbox" bind:checked={resource.transformable} /> Transformable</label>
      <label><input type="checkbox" bind:checked={resource.transferable} /> Transferable</label>
      <label><input type="checkbox" bind:checked={resource.location_dependent} /> Location dependent</label>
      <button onclick={() => manifest.resources.splice(i, 1)}>Remove resource {resource.name}</button>
    </fieldset>
  {/each}
</section>
