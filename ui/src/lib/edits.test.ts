import { describe, expect, it } from "vitest";
import {
  addModule,
  blankEntityType,
  blankGroup,
  blankProperty,
  blankResource,
  moveModule,
  removeModule,
  renameEntityType,
} from "./edits";

// Edits change the manifest they are given, in place; blanks return a new object.
const ids = (m: any) => m.modules.map((x: any) => x.id);
const withModules = (...names: string[]): any => ({
  modules: names.map((id) => ({ id, version: 1n, parameters: [] })),
});

describe("module edits", () => {
  const described = {
    id: "recipe",
    version: 3n,
    parameters: [
      { name: "good", value_type: "String", default: { String: "bread" }, unit: null },
      { name: "batch", value_type: { Integer: { min: 0n, max: null } }, default: { Integer: 8n }, unit: "loaf" },
    ],
    categories: ["Production"],
    requires: [],
    provides: [],
    conflicts: [],
  };

  it("adds a module with the catalogue's version and defaults, in parameter order", () => {
    const m: any = withModules("a");
    addModule(m, described);
    expect(m.modules[1]).toEqual({
      id: "recipe",
      version: 3n,
      parameters: [
        ["good", { String: "bread" }],
        ["batch", { Integer: 8n }],
      ],
    });
  });

  it("copies defaults rather than sharing them", () => {
    const m: any = withModules();
    addModule(m, described);
    m.modules[0].parameters[0][1].String = "cake";
    expect(described.parameters[0].default).toEqual({ String: "bread" });
  });

  it("moves a module by one place, and not past either end", () => {
    const m = withModules("a", "b", "c");
    moveModule(m, 1, -1);
    expect(ids(m)).toEqual(["b", "a", "c"]);
    moveModule(m, 1, 1);
    expect(ids(m)).toEqual(["b", "c", "a"]);
    moveModule(m, 0, -1);
    moveModule(m, 2, 1);
    expect(ids(m)).toEqual(["b", "c", "a"]);
  });

  it("removes a module", () => {
    const m = withModules("a", "b", "c");
    removeModule(m, 1);
    expect(ids(m)).toEqual(["a", "c"]);
  });
});

describe("renaming an entity type", () => {
  it("renames the type and every starting group that pointed at it", () => {
    const m: any = {
      entity_types: [
        { name: "household", version: 1n, properties: [] },
        { name: "bakery", version: 1n, properties: [] },
      ],
      initial: [
        { entity_type: "household", count: 10n, values: [], stocks: [] },
        { entity_type: "bakery", count: 1n, values: [], stocks: [] },
        { entity_type: "household", count: 2n, values: [], stocks: [] },
      ],
    };
    renameEntityType(m, 0, "family");
    expect(m.entity_types.map((t: any) => t.name)).toEqual(["family", "bakery"]);
    expect(m.initial.map((g: any) => g.entity_type)).toEqual(["family", "bakery", "family"]);
  });
});

describe("renaming by position", () => {
  it("does not merge types when a name passes through another type's name", () => {
    const m: any = {
      entity_types: [
        { name: "household", version: 1n, properties: [] },
        { name: "bakery", version: 1n, properties: [] },
      ],
      initial: [
        { entity_type: "household", count: 10n, values: [], stocks: [] },
        { entity_type: "bakery", count: 1n, values: [], stocks: [] },
      ],
    };
    renameEntityType(m, 1, "household");
    expect(m.entity_types.map((t: any) => t.name)).toEqual(["household", "household"]);
    renameEntityType(m, 1, "households");
    expect(m.entity_types.map((t: any) => t.name)).toEqual(["household", "households"]);
    // Both types now share "household", so the groups cannot be told apart and stay as they were.
    expect(m.initial.map((g: any) => g.entity_type)).toEqual(["household", "household"]);
  });

  it("leaves every starting group alone when the old name is shared by another type", () => {
    const m: any = {
      entity_types: [
        { name: "bakery", version: 1n, properties: [] },
        { name: "bakery", version: 1n, properties: [] },
      ],
      initial: [
        { entity_type: "bakery", count: 1n, values: [], stocks: [] },
        { entity_type: "bakery", count: 2n, values: [], stocks: [] },
      ],
    };
    renameEntityType(m, 1, "bakeryx");
    expect(m.entity_types.map((t: any) => t.name)).toEqual(["bakery", "bakeryx"]);
    expect(m.initial.map((g: any) => g.entity_type)).toEqual(["bakery", "bakery"]);
  });
});

describe("blanks", () => {
  it("blank entity type", () => {
    expect(blankEntityType("farm")).toEqual({ name: "farm", version: 1n, properties: [] });
  });

  it("blank property has the fields the examples use", () => {
    const p = blankProperty("need");
    expect(Object.keys(p).sort()).toEqual(
      ["default", "mutable", "name", "optional", "unit", "value_type"].sort(),
    );
    expect(p).toMatchObject({
      name: "need",
      value_type: { Integer: { min: null, max: null } },
      optional: false,
      default: { Integer: 0n },
      unit: null,
      mutable: false,
    });
  });

  it("blank resource has the fields the examples use", () => {
    const r = blankResource("bread");
    expect(Object.keys(r).sort()).toEqual(
      ["location_dependent", "name", "nature", "storable", "transferable", "transformable", "unit"].sort(),
    );
    expect(r.name).toBe("bread");
    expect(["Renewable", "Consumable"]).toContain(r.nature);
    for (const flag of ["storable", "transformable", "transferable", "location_dependent"]) {
      expect(typeof (r as any)[flag]).toBe("boolean");
    }
  });

  it("blank group", () => {
    expect(blankGroup("household")).toEqual({
      entity_type: "household",
      count: 1n,
      values: [],
      stocks: [],
    });
  });
});
