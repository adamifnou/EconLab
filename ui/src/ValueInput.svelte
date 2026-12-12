<script lang="ts">
  import { untrack } from "svelte";
  import { textToValue, valueToText, type Value, type ValueType } from "./lib/values";

  let {
    label,
    type,
    value,
    unit = null,
    invalid = false,
    onchange,
  }: {
    label: string;
    type: ValueType;
    value: Value | undefined;
    unit?: string | null;
    invalid?: boolean;
    onchange: (value: Value) => void;
  } = $props();

  const id = $props.id();
  const shown = $derived(value ? valueToText(value) : "");

  // What the user typed, kept while it does not convert so the manifest keeps its old value.
  let draft: string | undefined = $state();
  let error = $state("");

  // A change from outside (such as Use default) replaces the draft; the user's own edit keeps it.
  $effect(() => {
    const current = shown;
    untrack(() => {
      const parsed = draft === undefined ? undefined : textToValue(type, draft);
      if (!parsed || !("value" in parsed) || valueToText(parsed.value) !== current) {
        draft = undefined;
        error = "";
      }
    });
  });

  const edit = (text: string) => {
    draft = text;
    const parsed = textToValue(type, text);
    if ("value" in parsed) {
      error = "";
      onchange(parsed.value);
    } else error = parsed.error;
  };
</script>

<label for={id}>{label}</label>
{#if type === "Boolean"}
  <input {id} type="checkbox" aria-invalid={invalid ? "true" : undefined} checked={value?.Boolean === true} onchange={(e) => edit(String(e.currentTarget.checked))} />
{:else if typeof type === "object" && "Enumeration" in type}
  <select {id} aria-invalid={invalid ? "true" : undefined} value={draft ?? shown} onchange={(e) => edit(e.currentTarget.value)}>
    <option value=""></option>
    {#each type.Enumeration.allowed as choice}<option value={choice}>{choice}</option>{/each}
  </select>
{:else}
  <input {id} type="text" aria-invalid={invalid ? "true" : undefined} value={draft ?? shown} oninput={(e) => edit(e.currentTarget.value)} />
{/if}
{#if unit}<span>{unit}</span>{/if}
{#if error}<span role="alert">{error}</span>{/if}
