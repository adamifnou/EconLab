import { describe, expect, it } from "vitest";
import { experiments, hashText, p7c } from "./generate.ts";

// Ticket 84, criteria 4 and 5: p6 is 50 files, `experiments()["p6/<i>"]`, one per run i.
describe("p6", () => {
  const all = experiments() as Record<string, any>;
  const p7h = all["p7h/0"];

  it("starts p7h from the helicopter variant", () => {
    expect(p7h.manifest).toBe("../../ic1-helicopter.json");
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
  const p7h = (experiments() as Record<string, any>)["p7h/0"];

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

// Ticket 100, G1: main, ic2, p8, p7h and every sens-Sx are one file per seed, as p6 is: `<label>/<i>`.
describe("one file per seed", () => {
  const all = experiments() as Record<string, any>;
  const counts: [string, number, string][] = [
    ["main", 100, "ic1.json"],
    ["ic2", 20, "ic2.json"],
    ["p8", 50, "ic1.json"],
    ["p7h", 20, "ic1-helicopter.json"],
    ...Array.from({ length: 10 }, (_, i): [string, number, string] => [`sens-S${i + 1}`, 20, i === 1 ? "ic2.json" : "ic1.json"]),
  ];

  it("has exactly the per-seed keys, none of the old whole-label ones", () => {
    const perSeed = counts.flatMap(([label, n]) => Array.from({ length: n }, (_, i) => `${label}/${i}`));
    const keys = Object.keys(all);
    for (const key of perSeed) expect(keys).toContain(key);
    for (const [label] of counts) expect(keys).not.toContain(label);
    expect(keys.filter((k) => /^(main|ic2|p8|p7h|sens-S\d+)(\/|$)/.test(k)).length).toBe(perSeed.length);
  });

  it.each(counts.flatMap(([label, n, initial]) => [[label, 0, initial], [label, n - 1, initial]] as const))(
    "%s/%i has one seed hash_text(lengnick-2013/<label>/<i>) and the manifest ../../%s",
    (label, i, initial) => {
      const file = all[`${label}/${i}`];
      expect(file.manifest).toBe(`../../${initial}`);
      expect(file.seeds).toEqual([`@@${hashText(`lengnick-2013/${label}/${i}`)}@@`]);
      expect(file.every).toBe(21);
      expect(file.days).toBe(21 * (label === "main" || label === "ic2" ? 7_000 : label === "p7h" ? 1_600 : 2_000));
    },
  );

  it("keeps p8's 17 configurations in each file", () => {
    const f = all["p8/7"];
    expect(f.sweeps.map((s: any) => s.name)).toEqual(["kappa", "theta", "k"]);
    expect(f.sweeps.map((s: any) => s.values.length)).toEqual([6, 5, 5]);
  });
});

// Ticket 100, G2: only main and ic2 record firm_size (P4 reads it); every other label leaves it out.
describe("firm_size", () => {
  const all = experiments() as Record<string, any>;
  const has = (file: any) => file.metrics.some((m: any) => m.name === "firm_size");

  it("is recorded by main and ic2 only", () => {
    expect(has(all["main/0"])).toBe(true);
    expect(has(all["ic2/0"])).toBe(true);
    for (const key of ["p8/0", "p7h/0", "p6/0", "p6/49", ...Array.from({ length: 10 }, (_, i) => `sens-S${i + 1}/0`)]) {
      expect(has(all[key]), key).toBe(false);
    }
    expect(has(p7c(21 * 1_061))).toBe(false);
  });
});

// Ticket 100, G3: the money-circulation run (amendment 2026-12-29, second): one seed, 1,120 months, daily.
describe("circ", () => {
  it("is one seed on ic1, 23,520 days recorded every day, base only, money by type only", () => {
    const file = (experiments() as Record<string, any>)["circ"];
    expect(file).toBeDefined();
    const money = (entity_type: string) => ({ total: { entity_type, property: "money", over: "end" } });
    expect(file.manifest).toBe("../ic1.json");
    expect(file.seeds).toEqual([`@@${hashText("lengnick-2013/circ/0")}@@`]);
    expect(file.days).toBe(1_120 * 21);
    expect(file.every).toBe(1);
    expect(file.baseline).toBe("base");
    expect(file.scenarios).toEqual([{ name: "base", overrides: [] }]);
    expect(file.sweeps).toEqual([]);
    expect(file.metrics).toEqual([
      { name: "money_households", ...money("household") },
      { name: "money_firms", ...money("firm") },
    ]);
  });
});
