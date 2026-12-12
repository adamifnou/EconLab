import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { readManifest, writeManifest } from "./manifest_text";

const example = (name: string) =>
  readFileSync(fileURLToPath(new URL(`../../../examples/${name}`, import.meta.url)), "utf8");

describe("manifest text", () => {
  it.each(["first-village.json", "growth-village.json"])(
    "writes %s back byte for byte",
    (name) => {
      const text = example(name);
      expect(writeManifest(readManifest(text))).toBe(text);
    },
  );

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

  it("throws on text that is not JSON", () => {
    expect(() => readManifest("not json {")).toThrow();
  });
});
