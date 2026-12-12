<script lang="ts">
  import { modules as catalogue } from "./engine";
  import { addModule, moveModule, removeModule } from "./lib/edits";
  import { valueToText } from "./lib/values";
  import ValueInput from "./ValueInput.svelte";

  let { manifest = $bindable(), targets }: { manifest: any; targets: string[] } = $props();
  let toAdd = $state("");

  const setParameter = (module: any, name: string, value: unknown) => {
    const pair = module.parameters.find((p: any) => p[0] === name);
    if (pair) pair[1] = value;
    else module.parameters.push([name, value]);
  };
</script>

<section aria-label="Modules">
  <label for="add-module">Add module</label>
  <select id="add-module" bind:value={toAdd}>
    <option value=""></option>
    {#each catalogue as described}<option value={described.id}>{described.id}</option>{/each}
  </select>
  <button
    onclick={() => {
      const described = catalogue.find((c) => c.id === toAdd);
      if (described) addModule(manifest, described);
    }}>Add</button
  >

  {#each manifest.modules as module, i}
    <!-- svelte-ignore a11y_role_supports_aria_props_implicit -- the browser test reads aria-invalid on the group -->
    <fieldset aria-invalid={targets.includes(`module:${i}`) ? "true" : undefined}>
      <legend>Module {module.id}</legend>
      <button onclick={() => moveModule(manifest, i, -1)}>Move module {module.id} up</button>
      <button onclick={() => moveModule(manifest, i, 1)}>Move module {module.id} down</button>
      <button onclick={() => removeModule(manifest, i)}>Remove module {module.id}</button>
      <!-- Parameters the catalogue does not list stay visible so they can be removed. -->
      {#each module.parameters as pair, k}
        {#if !(catalogue.find((c) => c.id === module.id)?.parameters ?? []).some((p: any) => p.name === pair[0])}
          <div>
            <span>{pair[0]}: {valueToText(pair[1])}</span>
            <button onclick={() => module.parameters.splice(k, 1)}>Remove parameter {pair[0]}</button>
          </div>
        {/if}
      {/each}
      {#each catalogue.find((c) => c.id === module.id)?.parameters ?? [] as p}
        <!-- shortcut: Reference parameters have no input yet, upgrade when a catalogue module has one -->
        {#if p.value_type !== "Reference"}
          <div>
            <ValueInput
              label={p.name}
              type={p.value_type}
              unit={p.unit}
              value={module.parameters.find((q: any) => q[0] === p.name)?.[1]}
              invalid={targets.includes(`parameter:${i}:${p.name}`)}
              onchange={(v) => setParameter(module, p.name, v)}
            />
            {#if p.default !== null}
              <button onclick={() => setParameter(module, p.name, structuredClone(p.default))}>Use default for {p.name}</button>
            {/if}
          </div>
        {/if}
      {/each}
    </fieldset>
  {/each}
</section>
