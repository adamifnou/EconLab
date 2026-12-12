<script lang="ts">
  import { blankGroup } from "./lib/edits";
  import { valueToText } from "./lib/values";
  import ValueInput from "./ValueInput.svelte";

  let { manifest = $bindable() }: { manifest: any } = $props();
  const uid = $props.id();
  const whole = { Integer: { min: null, max: null } };

  const propertiesOf = (group: any): any[] =>
    manifest.entity_types.find((t: any) => t.name === group.entity_type)?.properties ?? [];

  const setValue = (group: any, name: string, value: unknown) => {
    const pair = group.values.find((p: any) => p[0] === name);
    if (pair) pair[1] = value;
    else group.values.push([name, value]);
  };
</script>

<section aria-label="Starting groups">
  <button onclick={() => manifest.initial.push(blankGroup(manifest.entity_types[0]?.name ?? ""))}>Add starting group</button>
  {#each manifest.initial as group, i}
    <fieldset>
      <legend>Starting group {i + 1}</legend>
      <label for="{uid}-{i}-type">Entity type</label>
      <select id="{uid}-{i}-type" bind:value={group.entity_type}>
        {#each manifest.entity_types as type}<option value={type.name}>{type.name}</option>{/each}
      </select>
      <ValueInput label="Count" type={whole} value={{ Integer: group.count }} onchange={(v) => (group.count = v.Integer)} />
      {#each propertiesOf(group) as property}
        <!-- shortcut: Reference properties have no input yet -->
        {#if property.value_type !== "Reference"}
          <ValueInput
            label={property.name}
            type={property.value_type}
            value={group.values.find((p: any) => p[0] === property.name)?.[1]}
            onchange={(v) => setValue(group, property.name, v)}
          />
        {/if}
      {/each}
      <!-- Values the type no longer has stay visible so they can be removed. -->
      {#each group.values as pair, k}
        {#if !propertiesOf(group).some((p) => p.name === pair[0])}
          <div>
            <span>{pair[0]}: {valueToText(pair[1])}</span>
            <button onclick={() => group.values.splice(k, 1)}>Remove value {pair[0]}</button>
          </div>
        {/if}
      {/each}
      <button onclick={() => group.stocks.push([manifest.resources[0]?.name ?? "", 0n])}>Add stock</button>
      {#each group.stocks as stock, j}
        <div>
          <label for="{uid}-{i}-{j}">Stock resource</label>
          <select id="{uid}-{i}-{j}" bind:value={stock[0]}>
            {#each manifest.resources as resource}<option value={resource.name}>{resource.name}</option>{/each}
          </select>
          <ValueInput label={stock[0]} type={whole} value={{ Integer: stock[1] }} onchange={(v) => (stock[1] = v.Integer)} />
          <button onclick={() => group.stocks.splice(j, 1)}>Remove stock {stock[0]}</button>
        </div>
      {/each}
      <button onclick={() => manifest.initial.splice(i, 1)}>Remove starting group {i + 1}</button>
    </fieldset>
  {/each}
</section>
