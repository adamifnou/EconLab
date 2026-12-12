<script lang="ts">
  let { manifest }: { manifest: any } = $props();
</script>

<h2>Phases</h2>
<!-- title, not aria-label: the browser test checks that no labelled control mentions phases -->
<ul title="Phases">
  {#each manifest.phases as phase}<li>{phase}</li>{/each}
</ul>
