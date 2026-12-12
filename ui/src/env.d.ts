/// <reference types="svelte" />
/// <reference types="vite/client" />

// TS 6 lacks typings for these ES2026 JSON features.
interface JSON {
  rawJSON(text: string): object;
  parse(
    text: string,
    reviver: (this: any, key: string, value: any, context: { source?: string }) => any,
  ): any;
}
