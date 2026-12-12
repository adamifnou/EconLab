<script lang="ts">
  import { PROPERTY_TYPES, blankEntityType, blankProperty, renameEntityType, retypeProperty, uniqueName } from "./lib/edits";
  import ValueInput from "./ValueInput.svelte";

  let { manifest = $bindable() }: { manifest: any } = $props();
  const uid = $props.id();
  const started: string[] = [];
  const kind = (valueType: any): string => (typeof valueType === "string" ? valueType : Object.keys(valueType)[0]);
</script>

<section aria-label="Entity types">
  <button onclick={() => manifest.entity_types.push(blankEntityType(uniqueName(manifest.entity_types, "entity_type")))}>Add entity type</button>
  {#each manifest.entity_types as type, i}
    <fieldset>
      <legend>Entity type {type.name}</legend>
      <label>Entity type name <input
          type="text"
          value={type.name}
          onfocus={() => (started[i] = type.name)}
          oninput={(e) => (type.name = e.currentTarget.value)}
          onchange={() => {
            // Groups move once, when the edit ends, from the name the edit started with.
            const final = type.name;
            type.name = started[i] ?? final;
            renameEntityType(manifest, i, final);
          }}
        /></label>
      <button onclick={() => manifest.entity_types.splice(i, 1)}>Remove entity type {type.name}</button>
      <button onclick={() => type.properties.push(blankProperty(uniqueName(type.properties, "property")))}>Add property</button>
      {#each type.properties as property, j}
        <div>
          <label>Property name <input type="text" bind:value={property.name} /></label>
          <label for="{uid}-{i}-{j}">Value type</label>
          <select id="{uid}-{i}-{j}" value={kind(property.value_type)} onchange={(e) => retypeProperty(property, e.currentTarget.value)}>
            {#each new Set([...PROPERTY_TYPES, kind(property.value_type)]) as option}<option value={option}>{option}</option>{/each}
          </select>
          {#if property.value_type !== "Reference"}
            <ValueInput label="Default" type={property.value_type} value={property.default} onchange={(v) => (property.default = v)} />
          {/if}
          <button onclick={() => type.properties.splice(j, 1)}>Remove property {property.name}</button>
        </div>
      {/each}
    </fieldset>
  {/each}
</section>
