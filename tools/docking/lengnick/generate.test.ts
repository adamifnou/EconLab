import { describe, expect, it } from "vitest";
import { experiments, hashText, p7c } from "./generate.ts";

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

// p7c: one file per cut tick, 125 seeds, base against a 5% drop on the day after that tick.
describe("p7c", () => {
  const tick = 21 * 1_061;
  const file = p7c(tick) as any;
  const p7h = (experiments() as Record<string, any>)["p7h"];

  it("runs 125 seeds of base and the drop on the helicopter variant", () => {
    expect(file.manifest).toBe("../ic1-helicopter.json");
    expect(file.days).toBe(60 * 21);
    expect(file.every).toBe(21);
    expect(file.baseline).toBe("base");
    expect(file.seeds).toEqual(Array.from({ length: 125 }, (_, j) => `@@${hashText(`lengnick-2013/p7c/${j}`)}@@`));
    expect(file.scenarios).toEqual([
      { name: "base", overrides: [] },
      {
        name: "drop",
        overrides: [
          { module: "issued_money", parameter: "scale_ppm", value: { Integer: 50_000 } },
          { module: "issued_money", parameter: "once", value: { Integer: 22_282 } },
        ],
      },
    ]);
    expect(file.metrics).toEqual([
      ...p7h.metrics,
      { name: "issued", total: { entity_type: "authority", property: "issued", over: "end" } },
    ]);
  });

  it("refuses a tick that is not a positive multiple of 21 and is not one of experiments()", () => {
    expect(() => p7c(20)).toThrow();
    expect(() => p7c(0)).toThrow();
    expect(Object.keys(experiments()).some((k) => k.startsWith("p7c"))).toBe(false);
  });
});
