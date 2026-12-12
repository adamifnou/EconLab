import type { Manifest } from "./manifest_text";

export const CATEGORIES = [
  "Behavior",
  "Information",
  "Demographics",
  "Production",
  "Allocation",
  "Finance",
  "Ownership",
  "Institutions",
  "ExternalSector",
];

export const newManifest = (engine: string): Manifest => ({
  format: 1n,
  name: "untitled",
  version: 1n,
  engine,
  modules: [],
  absent: [...CATEGORIES],
  entity_types: [],
  resources: [],
  initial: [],
  calendar: { unit: "day", periods: [] },
  phases: ["demographics", "policy", "information", "planning", "production", "allocation", "settlement", "insolvency"],
  seed: 1n,
});
