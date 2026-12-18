import { describe, expect, it } from "vitest";
import firstVillage from "../../../examples/first-village.json?raw";
import growthVillage from "../../../examples/growth-village.json?raw";
import variedVillage from "../../../examples/varied-village.json?raw";
import { readManifest, writeManifest } from "./manifest_text";

const examples: Record<string, string> = {
  "first-village.json": firstVillage,
  "growth-village.json": growthVillage,
  "varied-village.json": variedVillage,
};

describe("manifest text", () => {
  it.each(Object.keys(examples))(
    "writes %s back byte for byte",
    (name) => {
      const text = examples[name];
      expect(writeManifest(readManifest(text))).toBe(text);
    },
  );

  it("writes a property's ranged default back byte for byte, and a fixed one as a bare value", () => {
    const text = `{
  "entity_types": [
    {
      "properties": [
        {
          "name": "reserve",
          "default": {
            "Between": {
              "low": 0,
              "high": 6
            }
          }
        },
        {
          "name": "wage",
          "default": {
            "Integer": 5
          }
        }
      ]
    }
  ]
}`;
    expect(writeManifest(readManifest(text))).toBe(text);
  });

  it("keeps i64::MAX and u64::MAX exact, as BigInt", () => {
    const text = `{
  "seed": 18446744073709551615,
  "initial": [
    {
      "values": [
        [
          "stock",
          {
            "Integer": 9223372036854775807
          }
        ]
      ]
    }
  ]
}`;
    const m = readManifest(text) as any;
    expect(m.seed).toBe(18446744073709551615n);
    expect(m.initial[0].values[0][1].Integer).toBe(9223372036854775807n);
    expect(writeManifest(m)).toBe(text);
  });

  it("reads a decimal as a number and keeps it", () => {
    const text = `{
  "x": {
    "Decimal": 0.1
  }
}`;
    const m = readManifest(text) as any;
    expect(m.x.Decimal).toBe(0.1);
    expect(writeManifest(m)).toBe(text);
  });

  it("writes a manifest with a rules section back byte for byte", () => {
    const text = `{
  "seed": 42,
  "rules": [
    {
      "id": "minimum-hours",
      "name": "Minimum hours",
      "description": "Nobody works fewer than 4 hours.",
      "active": true,
      "phase": "planning",
      "priority": 0,
      "policy": "priority",
      "entity_type": "household",
      "when": {
        "property": "hours",
        "compare": "<",
        "value": 4
      },
      "then": {
        "property": "hours",
        "action": "at_least",
        "value": 4
      }
    }
  ]
}`;
    expect(writeManifest(readManifest(text))).toBe(text);
  });

  it("throws on text that is not JSON", () => {
    expect(() => readManifest("not json {")).toThrow();
  });
});
