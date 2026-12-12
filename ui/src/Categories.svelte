<script lang="ts">
  import { CATEGORIES } from "./lib/new_manifest";

  let { manifest = $bindable(), targets }: { manifest: any; targets: string[] } = $props();

  // Rebuilt in kernel order so the saved list stays canonical.
  const setAbsent = (category: string, absent: boolean) =>
    (manifest.absent = CATEGORIES.filter((c) => (c === category ? absent : manifest.absent.includes(c))));
</script>

<section aria-label="Categories">
  {#each CATEGORIES as category}
    <label>
      <input type="checkbox" aria-invalid={targets.includes(`category:${category}`) ? "true" : undefined} checked={manifest.absent.includes(category)} onchange={(e) => setAbsent(category, e.currentTarget.checked)} />
      {category} absent
    </label>
  {/each}
</section>
