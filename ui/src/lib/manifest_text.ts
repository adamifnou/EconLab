// Loose for now; it grows with the editor.
export type Manifest = Record<string, unknown>;

// Whole-number source text becomes BigInt so i64 and u64 stay exact.
export const readManifest = (text: string): Manifest =>
  JSON.parse(text, (_key, value, context: { source?: string }) =>
    typeof value === "number" && /^-?\d+$/.test(context.source ?? "") ? BigInt(context.source!) : value,
  );

export const writeManifest = (manifest: Manifest): string =>
  JSON.stringify(manifest, (_key, value) => (typeof value === "bigint" ? JSON.rawJSON(String(value)) : value), 2);
