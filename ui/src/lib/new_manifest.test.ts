import { describe, expect, it } from "vitest";
import { CATEGORIES, newManifest } from "./new_manifest";
import { readManifest, writeManifest } from "./manifest_text";

describe("new manifest", () => {
  it("lists the categories in kernel order", () => {
    expect(CATEGORIES).toEqual([
      "Behavior",
      "Information",
      "Demographics",
      "Production",
      "Allocation",
      "Finance",
      "Ownership",
      "Institutions",
      "ExternalSector",
    ]);
  });

  it("is the minimal manifest, with every category absent", () => {
    const m = newManifest("0.1.0");
    expect(m).toEqual({
      format: 1n,
      name: "untitled",
      version: 1n,
      engine: "0.1.0",
      modules: [],
      absent: [...CATEGORIES],
      entity_types: [],
      resources: [],
      initial: [],
      calendar: { unit: "day", periods: [] },
      phases: [
        "demographics",
        "policy",
        "information",
        "planning",
        "production",
        "allocation",
        "settlement",
        "insolvency",
      ],
      seed: 1n,
    });
  });

  it("survives writing and reading back", () => {
    const m = newManifest("0.1.0");
    expect(readManifest(writeManifest(m))).toEqual(m);
  });
});
