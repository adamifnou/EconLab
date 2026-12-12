import { CATEGORIES } from "./new_manifest";
import type { Manifest } from "./manifest_text";

export type Verdict = { ok: true } | { ok: false; stage: string; message: string };

// Finds the forms a refusal is about by matching whole words from the message, not per error variant.
export const refusalTargets = (verdict: Verdict, manifest: Manifest, catalogue: any[]): string[] => {
  if (verdict.ok) return [];
  const has = (word: string) =>
    new RegExp(`(?<![\\w-])${word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?![\\w-])`).test(verdict.message);
  const targets: string[] = [];
  if (has("model")) targets.push("model");
  for (const c of CATEGORIES) if (has(c)) targets.push(`category:${c}`);
  (manifest.modules as any[]).forEach((m, i) => {
    if (!has(m.id)) return;
    targets.push(`module:${i}`);
    const listed = catalogue.find((c) => c.id === m.id)?.parameters ?? [];
    const names = new Set<string>([...m.parameters.map(([n]: [string]) => n), ...listed.map((p: any) => p.name)]);
    for (const name of names) if (has(name)) targets.push(`parameter:${i}:${name}`);
  });
  return targets;
};
