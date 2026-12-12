import { describe, expect, it } from "vitest";
import { refusalTargets } from "./refusal";

const manifest: any = {
  modules: [
    { id: "subsistence", version: 2n, parameters: [["good", { String: "bread" }]] },
    {
      id: "recipe",
      version: 1n,
      parameters: [
        ["producer", { String: "bakery" }],
        ["labour_per_batch", { Integer: 8n }],
      ],
    },
  ],
  absent: ["Information"],
  entity_types: [],
  resources: [],
  initial: [],
};

// Message texts are the Display impl of ManifestError in crates/model/src/error.rs.
const refused = (message: string) => ({ ok: false as const, stage: "economy" as const, message });

describe("which forms a refusal points at", () => {
  it("points at nothing when the model is accepted", () => {
    expect(refusalTargets({ ok: true }, manifest)).toEqual([]);
  });

  it("points at the module a missing interface names", () => {
    const r = refused(
      "module recipe requires interface labour-market version 1, which no earlier module provides",
    );
    expect(refusalTargets(r, manifest)).toEqual(["module:1"]);
  });

  it("points at the parameter an invalid parameter names", () => {
    const r = refused(
      "parameter labour_per_batch of module recipe is invalid: the value is below the minimum",
    );
    expect(refusalTargets(r, manifest)).toContain("parameter:1:labour_per_batch");
  });

  it("points at the category left undeclared", () => {
    const r = refused(
      "category Finance is neither used by a listed module nor declared absent",
    );
    expect(refusalTargets(r, manifest)).toEqual(["category:Finance"]);
  });

  it("points at both the category and the module of a used-but-absent category", () => {
    const r = refused("category Information is declared absent but module subsistence belongs to it");
    const targets = refusalTargets(r, manifest);
    expect(targets).toContain("category:Information");
    expect(targets).toContain("module:0");
  });

  it("points at the model when its name is missing", () => {
    expect(refusalTargets(refused("the model needs a name"), manifest)).toEqual(["model"]);
  });

  it("points at nothing when the message names nothing in the manifest", () => {
    const r = refused("module ghost is not in the catalogue");
    expect(refusalTargets(r, { ...manifest, modules: [] })).toEqual([]);
  });
});
