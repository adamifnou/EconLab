import { describe, expect, it } from "vitest";
import { experiments, hashText } from "./generate.ts";

// Ticket 84, criteria 4 and 5: p6 is 50 files, `experiments()["p6/<i>"]`, one per run i.
describe("p6", () => {
  const all = experiments() as Record<string, any>;
  const p7h = all["p7h"];

  it("starts p7h from the helicopter variant", () => {
    expect(p7h.manifest).toBe("../ic1-helicopter.json");
  });

  it("has the 50 keys p6/0 .. p6/49", () => {
    const keys = Object.keys(all).filter((k) => k.startsWith("p6/"));
    expect(keys).toEqual(Array.from({ length: 50 }, (_, i) => `p6/${i}`));
  });

  it.each([0, 1, 49])("p6/%i runs base and the drop from one seed on the helicopter variant", (i) => {
    const file = all[`p6/${i}`];
    const x = Number(hashText(`lengnick-2013/p6/${i}/helicopter`) % 1_000_001n);
    expect(file.manifest).toBe("../../ic1-helicopter.json");
    expect(file.seeds).toEqual([`@@${hashText(`lengnick-2013/p6/${i}`)}@@`]);
    expect(file.days).toBe(1_600 * 21);
    expect(file.every).toBe(21);
    expect(file.baseline).toBe("base");
    expect(file.scenarios).toEqual([
      { name: "base", overrides: [] },
      {
        name: "drop",
        overrides: [
          { module: "issued_money", parameter: "scale_ppm", value: { Integer: x } },
          { module: "issued_money", parameter: "once", value: { Integer: 21_001 } },
        ],
      },
    ]);
    // The usual metrics (p7h's are exactly those) plus the authority's issued total at month end.
    expect(file.metrics).toEqual([
      ...p7h.metrics,
      { name: "issued", total: { entity_type: "authority", property: "issued", over: "end" } },
    ]);
  });
});
