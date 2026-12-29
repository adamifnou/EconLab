import { spawnSync } from "node:child_process";
import { createReadStream, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Readable } from "node:stream";
import { gunzipSync, createGunzip } from "node:zlib";
import { describe, expect, test } from "vitest";
import { engineMonths, readRows, reduceMonths, referenceMonths, reduceP6, reduceP7h, reduceP7c, reduceP8, reduceCirc, report, DEFAULT_RESULTS, type RunStats } from "./compare.ts";
import { hashRows, parseFingerprints } from "./fingerprint.ts";
import { crossCorrelogram, cycleLength, g1, clopperPearson, hodgesLehmann, hpCycle, mannWhitney, olsSlope, pairedT, percentile, spearman, varghaDelaney, welchT } from "./stats.ts";
import { simulate } from "./reference.ts";

const FIXTURE = new URL("./fixtures/main-0-120.json.gz", import.meta.url);
const whole = JSON.parse(gunzipSync(readFileSync(FIXTURE)).toString()) as { rows: unknown[] };

async function collect(rows: AsyncIterable<unknown>): Promise<unknown[]> {
  const out: unknown[] = [];
  for await (const row of rows) out.push(row);
  return out;
}

describe("readRows", () => {
  test("streams the rows of the runner's output one at a time, whatever the chunking", async () => {
    const rows = await collect(readRows(createReadStream(FIXTURE).pipe(createGunzip())));
    const committed = parseFingerprints(readFileSync(new URL("./fingerprint.txt", import.meta.url), "utf8")).get(120);
    expect(hashRows({ rows })).toBe(committed);
    expect(rows.length).toBe(whole.rows.length);
    expect(rows[0]).toEqual(whole.rows[0]);
    expect(rows.at(-1)).toEqual(whole.rows.at(-1));

    // 7-byte chunks split strings, numbers and arrays at every kind of boundary.
    const bytes = gunzipSync(readFileSync(FIXTURE));
    const tiny = Readable.from((function* () { for (let i = 0; i < bytes.length; i += 7) yield bytes.subarray(i, i + 7); })());
    expect(hashRows({ rows: await collect(readRows(tiny)) })).toBe(committed);
  });
});

type Row = { metric: string; tick: number; value: number | number[] };

const mean = (x: number[]) => x.reduce((a, b) => a + b, 0) / x.length;
const sum = (x: number[]) => x.reduce((a, b) => a + b, 0);
const BURN_IN = 20;

/** Per-month series of the measured months, computed here straight from the parsed document. */
function expected() {
  const by = new Map<number, Map<string, number | number[]>>();
  for (const r of whole.rows as Row[]) {
    const m = r.tick / 21;
    if (!by.has(m)) by.set(m, new Map());
    by.get(m)!.set(r.metric, r.value);
  }
  const num = (m: number, k: string) => by.get(m)!.get(k) as number;
  const months = [...by.keys()].sort((a, b) => a - b).filter((m) => m > BURN_IN);
  const col = (k: string) => months.map((m) => num(m, k));
  const uEnd = col("unemployed_end");
  const uStart = col("unemployed_start");
  const v = col("vacancies");
  const price = col("price_index.mean");
  const priceW = months.map((m) => num(m, "sales_money") / num(m, "sales_goods"));
  const dP = months.map((m, i) => price[i] / (i === 0 ? num(m - 1, "price_index.mean") : price[i - 1]) - 1);
  const unsat = months.map((m) => 1 - (num(m, "sales_goods") * 65536) / num(m, "planned"));
  const share = months.map((m) => num(m, "price_changed") / num(m, "firms"));
  const firms = sum(col("firms"));
  const sizes = months.flatMap((m) => by.get(m)!.get("firm_size") as number[]);
  const m2 = mean(share.map((x) => (x - mean(share)) ** 2));
  const m3 = mean(share.map((x) => (x - mean(share)) ** 3));
  const quarters = (x: number[]) => Array.from({ length: Math.floor(x.length / 3) }, (_, q) => x.slice(3 * q, 3 * q + 3));
  const output = quarters(uEnd).map((q) => sum(q.map((u) => 63 * (1000 - u))));
  const fig7 = (p: number[]) => {
    const lp = quarters(p).map((q) => Math.log(mean(q)));
    const lo = output.map(Math.log);
    const d = (x: number[]) => x.slice(1).map((a, i) => a - x[i]);
    return { hp: crossCorrelogram(hpCycle(lo, 1600), hpCycle(lp, 1600), 8), diff: crossCorrelogram(d(lo), d(lp), 8) };
  };
  return { uEnd, uStart, v, price, priceW, dP, unsat, share, firms, sizes, m3, m2, fig7, cuts: sum(col("wage_cuts")), cuts5: sum(col("cuts_5pct")), cuts10: sum(col("cuts_10pct")), idle: sum(col("idle_firms")) };
}

async function reduce(burnIn: number) {
  return reduceMonths(engineMonths(readRows(createReadStream(FIXTURE).pipe(createGunzip()))), { burnIn });
}

describe("reduceMonths on the engine's rows", () => {
  test("equals the statistics computed from the whole parsed document", async () => {
    const e = expected();
    const s = await reduce(BURN_IN);
    expect(s.months).toBe(100);
    expect(s.p1.meanU).toBeCloseTo(mean(e.uEnd), 9);
    expect(s.p1.maxU).toBe(336); // read off the unemployed_end rows of months 21..120
    expect(s.p1.p95Unsat).toBeCloseTo(percentile(e.unsat, 95), 12);
    expect(s.p1.p95Unsat).toBeGreaterThanOrEqual(0);
    expect(s.p1.p95Unsat).toBeLessThanOrEqual(1);
    expect(s.dP).toHaveLength(100);
    expect(s.dP[0]).toBeCloseTo(e.dP[0], 12);
    s.dP.forEach((x, i) => expect(x).toBeCloseTo(e.dP[i], 12));
    expect(s.p2Rho).toBeCloseTo(spearman(e.dP, e.uEnd), 9);
    expect(s.p3Rho).toBeCloseTo(spearman(e.v, e.uStart), 9);
    expect(s.p4G1).toBeCloseTo(g1(e.sizes), 9);
    expect(s.p5.medianShare).toBeCloseTo(percentile(e.share, 50), 12);
    expect(s.p5.g1Share).toBeCloseTo(e.m3 / e.m2 ** 1.5, 9);
    const r = s.reported;
    expect(r.meanV).toBeCloseTo(mean(e.v), 9);
    expect(r.idleShare).toBeCloseTo(e.idle / e.firms, 12);
    expect(r.cutRate).toBeCloseTo(e.cuts / e.firms, 12);
    expect(r.cutRate).toBeCloseTo(6458 / 10000, 12); // Σ wage_cuts 6,458 over 10,000 firm-months
    expect(r.cut5Rate).toBeCloseTo(e.cuts5 / e.firms, 12);
    expect(r.cut10Rate).toBeCloseTo(e.cuts10 / e.firms, 12);
    expect(r.meanPrice).toBeCloseTo(mean(e.price), 9);
    expect(r.meanPriceWeighted).toBeCloseTo(mean(e.priceW), 9);
    expect(r.minEmployment).toBe(1000 - 336);
    expect(r.cycleLength).toBeCloseTo(cycleLength(e.uEnd, 5, 50), 9);
    expect(r.fallbacks).toBeNull();
    const fu = e.fig7(e.price);
    const fw = e.fig7(e.priceW);
    for (const [got, want] of [[r.fig7.hp.unweighted, fu.hp], [r.fig7.diff.unweighted, fu.diff], [r.fig7.hp.weighted, fw.hp], [r.fig7.diff.weighted, fw.diff]] as [number[], number[]][]) {
      expect(got).toHaveLength(17);
      got.forEach((x, i) => expect(x).toBeCloseTo(want[i], 9));
    }
    // T = 100 < 1000, so the first-1000 window is the whole run.
    expect(s.first1000.meanU).toBeCloseTo(s.p1.meanU, 12);
    expect(s.first1000.maxU).toBe(s.p1.maxU);
    expect(s.first1000.p95Unsat).toBeCloseTo(s.p1.p95Unsat, 12);
    expect(s.first1000.p2Rho).toBeCloseTo(s.p2Rho, 12);
    expect(s.first1000.p3Rho).toBeCloseTo(s.p3Rho, 12);
  });

  test("months with vacancies_end give the S3 statistics; without it s3 is null", async () => {
    const vEnd = (m: number) => ((m * 37) % 101) + 1;
    const rows = (whole.rows as Row[]).flatMap((r) => (r.metric === "vacancies" ? [r, { ...r, metric: "vacancies_end", value: vEnd(r.tick / 21) }] : [r]));
    async function* stream() { yield* rows; }
    const got = (await reduceMonths(engineMonths(stream()), { burnIn: BURN_IN })).s3;

    const by = new Map<number, Map<string, number>>();
    for (const r of whole.rows as Row[]) if (typeof r.value === "number") (by.get(r.tick / 21) ?? by.set(r.tick / 21, new Map()).get(r.tick / 21)!).set(r.metric, r.value);
    const at = (m: number, k: string) => by.get(m)!.get(k)!;
    const months = Array.from({ length: 100 }, (_, i) => BURN_IN + 1 + i); // 21..120; the bases reach back to months 20, 18 and 9
    const uEnd = months.map((m) => at(m, "unemployed_end"));
    const price = (m: number) => at(m, "price_index.mean");
    const priceW = (m: number) => at(m, "sales_money") / at(m, "sales_goods");
    const change = (f: (m: number) => number, lag: number) => months.map((m) => f(m) / f(m - lag) - 1);
    expect(got).not.toBeNull();
    expect(got!.p2Weighted).toBeCloseTo(spearman(change(priceW, 1), uEnd), 9);
    expect(got!.p2Delta3).toBeCloseTo(spearman(change(price, 3), uEnd), 9);
    expect(got!.p2Delta12).toBeCloseTo(spearman(change(price, 12), uEnd), 9);
    expect(got!.p3End).toBeCloseTo(spearman(months.map(vEnd), uEnd), 9);
    expect((await reduce(BURN_IN)).s3).toBeNull();
  });

  test("rows without a firm_size metric (sens and p8 runs) give p4G1 null and every other statistic unchanged", async () => {
    const rowsOf = async function* () {
      for await (const row of readRows(createReadStream(FIXTURE).pipe(createGunzip()))) if ((row as { metric: string }).metric !== "firm_size") yield row;
    };
    const without = await reduceMonths(engineMonths(rowsOf()), { burnIn: BURN_IN });
    const full = await reduce(BURN_IN);
    expect(without.p4G1).toBeNull();
    expect({ ...without, p4G1: 0 }).toEqual({ ...full, p4G1: 0 });
  });

  test("a burn-in of 0 is refused: the base price of the first change is the last burn-in month", async () => {
    await expect(Promise.resolve().then(() => reduce(0))).rejects.toThrow(/burn/i);
  });
});

describe("reduceMonths on the reference model's records", () => {
  const records = simulate({ start: "ic1", seed: 1, burnIn: 0, months: 120 });
  const reduceRef = (rs: typeof records, burnIn: number) => reduceMonths(referenceMonths(rs), { burnIn });
  const keys = (o: unknown, path = ""): string[] =>
    o !== null && typeof o === "object" && !Array.isArray(o)
      ? Object.entries(o).flatMap(([k, v]) => keys(v, `${path}.${k}`))
      : [path];

  test("equals the statistics computed from the records, with the same keys as the engine's", async () => {
    const ms = records.slice(BURN_IN);
    const col = <T,>(f: (r: (typeof records)[number]) => T) => ms.map(f);
    const uEnd = col((r) => r.unemployedEnd);
    const price = col((r) => r.priceIndex);
    const priceW = col((r) => r.priceIndexWeighted);
    const dP = ms.map((r, i) => r.priceIndex / records[BURN_IN - 1 + i].priceIndex - 1);
    const share = col((r) => r.priceChangeShare);
    const firms = sum(col((r) => r.firmSizes.length));
    const cutsOf = (min: number) => sum(col((r) => r.emergencyCuts.filter((c) => (c.from - c.to) / c.from >= min).length));
    const m2 = mean(share.map((x) => (x - mean(share)) ** 2));
    const m3 = mean(share.map((x) => (x - mean(share)) ** 3));
    const quarters = (x: number[]) => Array.from({ length: Math.floor(x.length / 3) }, (_, q) => x.slice(3 * q, 3 * q + 3));
    const lo = quarters(uEnd).map((q) => Math.log(sum(q.map((u) => 63 * (1000 - u)))));
    const d = (x: number[]) => x.slice(1).map((a, i) => a - x[i]);
    const fig7 = (p: number[]) => {
      const lp = quarters(p).map((q) => Math.log(mean(q)));
      return { hp: crossCorrelogram(hpCycle(lo, 1600), hpCycle(lp, 1600), 8), diff: crossCorrelogram(d(lo), d(lp), 8) };
    };

    const s = await reduceRef(records, BURN_IN);
    expect(s.months).toBe(100);
    expect(s.p1.meanU).toBeCloseTo(mean(uEnd), 9);
    expect(s.p1.maxU).toBe(Math.max(...uEnd));
    expect(s.p1.p95Unsat).toBeCloseTo(percentile(col((r) => r.unsatisfiedDemand), 95), 12);
    expect(s.dP).toHaveLength(100);
    s.dP.forEach((x, i) => expect(x).toBeCloseTo(dP[i], 12));
    expect(s.p2Rho).toBeCloseTo(spearman(dP, uEnd), 9);
    expect(s.p3Rho).toBeCloseTo(spearman(col((r) => r.vacancies), col((r) => r.unemployedStart)), 9);
    expect(s.p4G1).toBeCloseTo(g1(ms.flatMap((r) => r.firmDemand)), 9);
    expect(s.p5.medianShare).toBeCloseTo(percentile(share, 50), 12);
    expect(s.p5.g1Share).toBeCloseTo(m3 / m2 ** 1.5, 9);
    const r = s.reported;
    expect(r.meanV).toBeCloseTo(mean(col((x) => x.vacancies)), 9);
    expect(r.idleShare).toBeCloseTo(sum(col((x) => x.firmSizes.filter((n) => n === 0).length)) / firms, 12);
    expect(r.cutRate).toBeCloseTo(sum(col((x) => x.emergencyCuts.length)) / firms, 12);
    expect(r.cut5Rate).toBeCloseTo(cutsOf(0.05) / firms, 12);
    expect(r.cut10Rate).toBeCloseTo(cutsOf(0.1) / firms, 12);
    expect(r.meanPrice).toBeCloseTo(mean(price), 9);
    expect(r.meanPriceWeighted).toBeCloseTo(mean(priceW), 9);
    expect(r.minEmployment).toBe(1000 - Math.max(...uEnd));
    expect(r.cycleLength).toBeCloseTo(cycleLength(uEnd, 5, 50), 9);
    expect(r.fallbacks).toBe(sum(col((x) => x.fallbacks)));
    const fu = fig7(price);
    const fw = fig7(priceW);
    for (const [got, want] of [[r.fig7.hp.unweighted, fu.hp], [r.fig7.diff.unweighted, fu.diff], [r.fig7.hp.weighted, fw.hp], [r.fig7.diff.weighted, fw.diff]] as [number[], number[]][]) {
      got.forEach((x, i) => expect(x).toBeCloseTo(want[i], 9));
    }
    expect(s.first1000.p95Unsat).toBeCloseTo(s.p1.p95Unsat, 12);

    const engine = await reduce(BURN_IN);
    expect(keys({ ...s, dP: 0 }).sort()).toEqual(keys({ ...engine, dP: 0 }).sort());
  });

  test("a run with burn-in k-1 reduced with 1 equals a run with no burn-in reduced with k", async () => {
    const shorter = simulate({ start: "ic1", seed: 1, burnIn: BURN_IN - 1, months: 120 - (BURN_IN - 1) });
    expect(await reduceRef(shorter, 1)).toEqual(await reduceRef(records, BURN_IN));
  });
});

describe("reduceP6", () => {
  // Ten months, ticks 21..210; the shock is at tick 105 and the last 3 months (8..10) are compared.
  // Months 1..7 carry values that would change every result if they leaked into the window.
  const SEED = 42;
  const row = (metric: string, scenario: string, month: number, value: number) => ({ metric, scenario, seed: SEED, tick: 21 * month, value });
  const series: Record<string, Record<string, number[]>> = {
    base: {
      "price_index.mean": [900, 900, 900, 900, 900, 900, 900, 100, 200, 300],
      unemployed_end: [0, 0, 0, 0, 0, 0, 0, 100, 200, 300],
    },
    drop: {
      "price_index.mean": [1, 1, 1, 1, 1, 1, 1, 150, 300, 450],
      unemployed_end: [999, 999, 999, 999, 999, 999, 999, 50, 150, 250],
      issued: [999, 999, 999, 999, 1_000_000, 1_100_000, 999, 999, 999, 999], // months 5 (tick 105) and 6 (tick 126)
    },
  };
  async function* rows() {
    for (const scenario of ["base", "drop"]) // as the runner emits: all base rows, then all drop rows
      for (let m = 1; m <= 10; m++) {
        yield row("vacancies", scenario, m, 7); // a metric the reduction ignores
        for (const [metric, values] of Object.entries(series[scenario])) yield row(metric, scenario, m, values[m - 1]);
      }
  }

  test("price, output and money changes of the shocked run against the base run", async () => {
    const r = await reduceP6(rows(), { shockTick: 5 * 21, last: 3 });
    expect(r.dP).toBeCloseTo(0.5, 12); // drop mean (150+300+450)/3 = 300 over base mean (100+200+300)/3 = 200, minus 1
    expect(r.dY).toBeCloseTo(0.0625, 12); // 63 x (1000-U): drop 63x850 = 53,550 over base 63x800 = 50,400, minus 1
    expect(r.dm).toBeCloseTo(0.1, 12); // issued 1,100,000 at tick 126 over 1,000,000 at tick 105, minus 1
  });
});

describe("reduceP7h", () => {
  // burn-in 3 months, then 20 months t = 1..20 at months 4..23 (tick 21 x month); the first 4 (skip) cannot be picked.
  const opts = { burnIn: 3, months: 20, skip: 4 };
  async function* rowsFor(employment: number[]) {
    for (let m = 1; m <= 3; m++) {
      yield { metric: "unemployed_end", scenario: "base", seed: 7, tick: 21 * m, value: m === 2 ? 0 : 999 }; // E = 1000 or 1: must not reach the percentiles
    }
    for (const [i, e] of employment.entries()) {
      yield { metric: "vacancies", scenario: "base", seed: 7, tick: 21 * (4 + i), value: 5 };
      yield { metric: "unemployed_end", scenario: "base", seed: 7, tick: 21 * (4 + i), value: 1000 - e };
    }
  }

  test("first recession and boom month after the skip, by nearest-rank p10 and p90, as absolute ticks", async () => {
    //            t:  1    2    3    4    5    6    7    8    9   10   11   12   13   14   15   16   17   18   19   20
    const e = [5, 950, 500, 500, 400, 300, 600, 700, 800, 200, 500, 500, 500, 500, 500, 500, 500, 500, 500, 900];
    // Sorted: 5, 200, 300, 400, 500 x11, 600, 700, 800, 900, 950. p10 = 2nd = 200; p90 = ceil(0.9 x 20) = 18th = 800.
    // Recession: first t > 4 with E <= 200 is t = 10 (equal to p10; t = 1 is inside the skip). Tick (3 + 10) x 21 = 273.
    // Boom: first t > 4 with E >= 800 is t = 9 (equal to p90; t = 2 is inside the skip). Tick (3 + 9) x 21 = 252.
    expect(await reduceP7h(rowsFor(e), opts)).toEqual({ recessionTick: 273, boomTick: 252 });
  });

  test("a threshold only reached inside the skip gives null", async () => {
    // E = 5, 5, then 500 x 18: p10 = 2nd smallest = 5, reached only at t = 1, 2 -> null.
    // p90 = 18th = 500, first reached at t = 5 -> tick (3 + 5) x 21 = 168.
    expect(await reduceP7h(rowsFor([5, 5, ...Array(18).fill(500)]), opts)).toEqual({ recessionTick: null, boomTick: 168 });
  });
});

describe("reduceP7c", () => {
  // Three seeds in the order 30, 10, 20, as the runner emits them: scenario-major, so every base run, then every drop run.
  // Each run continues from a checkpoint: its first row is at tick 22,302, not 21. Five months are recorded, 3 are used.
  const FIRST = 22_302;
  const U: Record<string, Record<number, number[]>> = {
    base: { 30: [100, 200, 300, 0, 0], 10: [0, 0, 0, 0, 0], 20: [500, 500, 500, 0, 0] },
    drop: { 30: [50, 150, 250, 999, 999], 10: [100, 100, 100, 999, 999], 20: [400, 500, 600, 999, 999] },
  };
  async function* rows() {
    for (const scenario of ["base", "drop"])
      for (const seed of [30, 10, 20])
        for (const [i, u] of U[scenario][seed].entries()) {
          yield { metric: "vacancies", scenario, seed, tick: FIRST + 21 * i, value: 1 };
          yield { metric: "unemployed_end", scenario, seed, tick: FIRST + 21 * i, value: u };
        }
  }

  test("relative output gap of the drop run over the first months, per seed in order of appearance, and its mean", async () => {
    const r = await reduceP7c(rows(), { months: 3 });
    // Y = 63 x (1000 - U); the 63 cancels in D. Months 1..3 only.
    // seed 30: base E = 900, 800, 700 (mean 800); drop 950, 850, 750 (mean 850): D = 50 / 800 = 0.0625
    // seed 10: base 1000; drop 900: D = -100 / 1000 = -0.1
    // seed 20: base 500; drop 600, 500, 400 (mean 500): D = 0
    expect(r.D).toHaveLength(3);
    [0.0625, -0.1, 0].forEach((d, j) => expect(r.D[j]).toBeCloseTo(d, 12));
    expect(r.meanD).toBeCloseTo(-0.0125, 12); // (0.0625 - 0.1 + 0) / 3
  });
});

describe("reduceP8", () => {
  // Scenario names as the runner gives sweep points: `<sweep>=<value>` (crates/experiment/src/experiment.rs).
  // Five months; burn-in 2 leaves months 3..5. unsat = 1 - sales_goods x 65,536 / planned, 0 if nothing was planned.
  const M = 65_536;
  const data: Record<string, { u: number[]; goods: number[]; planned: number[] }> = {
    base: { u: [999, 999, 10, 20, 30], goods: [0, 0, 90, 80, 100], planned: Array(5).fill(100 * M) },
    "kappa=0": { u: [999, 999, 40, 40, 40], goods: [0, 0, 50, 0, 100], planned: [100 * M, 100 * M, 100 * M, 0, 100 * M] },
    "theta=100000": { u: [999, 999, 0, 0, 60], goods: [0, 0, 2, 2, 1], planned: [2 * M, 2 * M, 2 * M, 2 * M, 2 * M] },
  };
  async function* rows() {
    for (const [scenario, d] of Object.entries(data))
      for (let i = 0; i < 5; i++)
        for (const [metric, value] of [["unemployed_end", d.u[i]], ["sales_goods", d.goods[i]], ["planned", d.planned[i]], ["vacancies", 7]] as const)
          yield { metric, scenario, seed: 5, tick: 21 * (i + 1), value };
  }

  test("mean unemployment and mean unsatisfied demand per scenario after the burn-in", async () => {
    const r = await reduceP8(rows(), { burnIn: 2 });
    expect(Object.keys(r).sort()).toEqual(["base", "kappa=0", "theta=100000"]);
    // base: U 10, 20, 30 -> 20; unsat 1-90/100, 1-80/100, 1-100/100 = 0.1, 0.2, 0 -> 0.1
    expect(r.base.meanU).toBeCloseTo(20, 12);
    expect(r.base.meanUnsat).toBeCloseTo(0.1, 12);
    // kappa=0: U 40; unsat 0.5, 0 (planned 0 counts as 0), 0 -> 1/6
    expect(r["kappa=0"].meanU).toBeCloseTo(40, 12);
    expect(r["kappa=0"].meanUnsat).toBeCloseTo(1 / 6, 12);
    // theta=100000: U 0, 0, 60 -> 20; unsat 0, 0, 1-1/2 = 0.5 -> 1/6
    expect(r["theta=100000"].meanU).toBeCloseTo(20, 12);
    expect(r["theta=100000"].meanUnsat).toBeCloseTo(1 / 6, 12);
  });
});

describe("reduceCirc", () => {
  // Protocol defaults: days 21, burnInMonths 1000, total 106,000 x 10^9, lastMonths 3 (the last 63 days),
  // lateDay 20 compared with earlyDay 1. Shrunk here: 3 days a month, 4 months, total 100.
  const opts = { days: 3, burnInMonths: 1, total: 100, lastMonths: 3, lateDay: 2, earlyDay: 1 };
  // Households' money by tick 1..12; month 1 (ticks 1..3) is the burn-in decoy.
  const households = [1, 2, 3, 50, 60, 70, 70, 60, 50, 80, 60, 40];
  async function* rows(firmsBump = 0) {
    for (const [i, h] of households.entries()) {
      yield { metric: "vacancies", scenario: "base", seed: 1, tick: i + 1, value: 7 };
      yield { metric: "money_households", scenario: "base", seed: 1, tick: i + 1, value: h };
      yield { metric: "money_firms", scenario: "base", seed: 1, tick: i + 1, value: 100 - h + (i === 1 ? firmsBump : 0) };
    }
  }

  test("household share of money by day of the month, the last months, and day 2 below day 1", async () => {
    const r = await reduceCirc(rows(), opts);
    // Share = households / (households + firms) = households / 100. Months 2..4 are the measured ones.
    // Day 1: (50, 70, 80) -> 200/300; day 2: (60, 60, 60) -> 0.6; day 3: (70, 50, 40) -> 160/300.
    expect(r.shareByDay).toHaveLength(3);
    [200 / 300, 0.6, 160 / 300].forEach((s, d) => expect(r.shareByDay[d]).toBeCloseTo(s, 12));
    // The last 3 months, 9 days, in order.
    [0.5, 0.6, 0.7, 0.7, 0.6, 0.5, 0.8, 0.6, 0.4].forEach((s, i) => expect(r.last63[i]).toBeCloseTo(s, 12));
    expect(r.last63).toHaveLength(9);
    // Day 2 below day 1: month 2 no (60 vs 50), month 3 yes (60 vs 70), month 4 yes (60 vs 80).
    expect(r.day20BelowDay1).toBeCloseTo(2 / 3, 12);
    expect(r.conserved).toBe(true);
  });

  test("one burn-in row off the total makes conserved false", async () => {
    expect((await reduceCirc(rows(1), opts)).conserved).toBe(false); // tick 2 is in the burn-in month
  });
});

describe("report: docking", () => {
  const N = 40; // the A interval must fit in [0.29, 0.71]: perfectly interleaved samples of 30 give a lower end of 0.288
  /** A plausible RunStats whose seven docking statistics are lines in k; engine and reference interleave (k = 2i, 2i + 1). */
  function runStats(k: number, reference: boolean, shiftMeanU: number): RunStats {
    const curve = [0.5, 0.6, 0.7, 0.8, 0.9, 1, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0, -0.1];
    return {
      months: 6000,
      p1: { meanU: 10 + 0.1 * k + shiftMeanU, maxU: 40 + k, p95Unsat: 0.0005 + 1e-5 * k },
      p2Rho: -0.3 + 0.001 * k,
      p3Rho: -0.5 + 0.001 * k,
      p4G1: 2 + 0.01 * k,
      p5: { medianShare: 0.09 + 0.0005 * k, g1Share: 1 + 0.01 * k },
      reported: {
        meanV: 30 + k, idleShare: 0.01, cutRate: 0.5, cut5Rate: 0.4, cut10Rate: 0.3, meanPrice: 1 + k, meanPriceWeighted: 1 + k,
        minEmployment: 900, cycleLength: 50 + k,
        fig7: { hp: { unweighted: curve, weighted: curve }, diff: { unweighted: curve, weighted: curve } },
        fallbacks: reference ? k : null,
      },
      dP: [0.001, -0.001],
      first1000: { meanU: 10, maxU: 40, p95Unsat: 0.0005, p2Rho: -0.3, p3Rho: -0.5 },
    };
  }
  function directory(opts: { reference: boolean; shift?: number }): string {
    const dir = mkdtempSync(join(tmpdir(), "lengnick-report-"));
    mkdirSync(join(dir, "main"));
    for (let i = 0; i < N; i++) writeFileSync(join(dir, "main", `${i}.json`), JSON.stringify(runStats(2 * i, false, 0)));
    if (opts.reference) {
      mkdirSync(join(dir, "reference"));
      for (let i = 0; i < N; i++) writeFileSync(join(dir, "reference", `${i + 1}.json`), JSON.stringify(runStats(2 * i + 1, true, opts.shift ?? 0)));
    }
    return dir;
  }
  const STATS: [string, (s: RunStats) => number][] = [
    ["p1.meanU", (s) => s.p1.meanU], ["p1.maxU", (s) => s.p1.maxU], ["p1.p95Unsat", (s) => s.p1.p95Unsat],
    ["p2Rho", (s) => s.p2Rho], ["p3Rho", (s) => s.p3Rho], ["p4G1", (s) => s.p4G1], ["p5.medianShare", (s) => s.p5.medianShare],
  ];
  const median = (x: number[]) => percentile(x, 50);

  test("per statistic: both medians and the three tests against stats.ts, with the verdicts; all seven agreeing docks", async () => {
    const r = await report(directory({ reference: true }));
    for (const [name, pick] of STATS) {
      const x = Array.from({ length: N }, (_, i) => pick(runStats(2 * i, false, 0)));
      const y = Array.from({ length: N }, (_, i) => pick(runStats(2 * i + 1, true, 0)));
      const got = r.docking.statistics[name];
      expect(got.engineMedian).toBeCloseTo(median(x), 12);
      expect(got.referenceMedian).toBeCloseTo(median(y), 12);
      expect(got.mannWhitney).toEqual(mannWhitney(x, y, 0.01));
      expect(got.A).toEqual(varghaDelaney(x, y));
      expect(got.hodgesLehmann).toEqual(hodgesLehmann(x, y));
      const A = varghaDelaney(x, y);
      expect(got.consistent).toBe(!mannWhitney(x, y, 0.01).reject && A.lower >= 0.29 && A.upper <= 0.71);
      expect(got.consistent).toBe(true); // interleaved samples: A = 0.5, nothing rejects
    }
    expect(r.docking.docks).toBe(true);
    expect(r.docking.reportedOnly.fallbacks).toBeDefined();
  });

  test("one clearly shifted statistic is not consistent and the docking fails", async () => {
    const r = await report(directory({ reference: true, shift: 100 })); // reference meanU 100 above the engine's
    expect(r.docking.statistics["p1.meanU"].consistent).toBe(false);
    expect(r.docking.statistics["p1.meanU"].mannWhitney.reject).toBe(true);
    expect(r.docking.statistics["p1.maxU"].consistent).toBe(true);
    expect(r.docking.docks).toBe(false);
  });

  test("without a reference directory there is no docking", async () => {
    const r = await report(directory({ reference: false }));
    expect("docking" in r).toBe(false);
  });
});

describe("report: the paper's P1-P5 and IC-2", () => {
  const v = (i: number) => (i * 37) % 100; // a permutation of 0..99, so file order is not sorted order
  const curve = Array(17).fill(0.5);
  /** Run i of main: P1 values rise with v(i); P2 < 0 in 95 runs, P3 in 94, P4 g1 > 0 in 96, P5 g1 > 0 in 99. */
  function main(i: number, meanUShift = 0, p95Shift = 0): RunStats {
    return {
      months: 6000,
      p1: { meanU: 5 + 0.1 * v(i) + meanUShift, maxU: 40 + 0.5 * v(i), p95Unsat: 0.0005 + 1e-5 * v(i) + p95Shift },
      p2Rho: i < 95 ? -0.1 : 0.1,
      p3Rho: i < 94 ? -0.1 : 0.1,
      p4G1: i < 96 ? 1 + 0.02 * i : -0.5,
      p5: { medianShare: 0.05 + 0.001 * v(i), g1Share: i < 99 ? 1 : -1 },
      reported: {
        meanV: 30, idleShare: 0.01, cutRate: 0.5, cut5Rate: 0.4, cut10Rate: 0.3, meanPrice: 1, meanPriceWeighted: 1,
        minEmployment: 900, cycleLength: 50, fig7: { hp: { unweighted: curve, weighted: curve }, diff: { unweighted: curve, weighted: curve } }, fallbacks: null,
      },
      dP: [0.001],
      first1000: { meanU: 10, maxU: 40, p95Unsat: 0.0005, p2Rho: -0.1, p3Rho: -0.1 },
    };
  }
  function directory(runs: number, ic2Shift?: number, p95Shift = 0): string {
    const dir = mkdtempSync(join(tmpdir(), "lengnick-paper-"));
    mkdirSync(join(dir, "main"));
    for (let i = 0; i < runs; i++) writeFileSync(join(dir, "main", `${i}.json`), JSON.stringify(main(i, 0, p95Shift)));
    if (ic2Shift !== undefined) {
      mkdirSync(join(dir, "ic2"));
      for (let i = 0; i < 20; i++) writeFileSync(join(dir, "ic2", `${i}.json`), JSON.stringify(main(i, ic2Shift)));
    }
    return dir;
  }

  test("P1 bands by the 42nd and 59th values, P2-P5 sign counts with their exact intervals", async () => {
    const { paper } = await report(directory(100));
    // Sorted values are the v = 0..99 line, so the 42nd is v = 41 and the 59th is v = 58.
    expect(paper.p1.meanU.low).toBeCloseTo(5 + 0.1 * 41, 12); // 9.1
    expect(paper.p1.meanU.high).toBeCloseTo(5 + 0.1 * 58, 12); // 10.8, inside [4, 16]
    expect(paper.p1.meanU.pass).toBe(true);
    expect(paper.p1.maxU.low).toBeCloseTo(60.5, 12);
    expect(paper.p1.maxU.high).toBeCloseTo(69, 12); // inside [30, 90]
    expect(paper.p1.maxU.pass).toBe(true);
    expect(paper.p1.p95Unsat.low).toBeCloseTo(0.0005 + 1e-5 * 41, 12);
    expect(paper.p1.p95Unsat.high).toBeCloseTo(0.0005 + 1e-5 * 58, 12); // 0.00108 > 0.001
    expect(paper.p1.p95Unsat.pass).toBe(false);
    expect(paper.p1.pass).toBe(false);

    const check = (got: { count: number; n: number; interval: { lower: number; upper: number }; pass: boolean }, count: number, pass: boolean) => {
      expect(got.count).toBe(count);
      expect(got.n).toBe(100);
      expect(got.interval).toEqual(clopperPearson(count, 100));
      expect(got.pass).toBe(pass);
    };
    check(paper.p2, 95, true); // exactly 95 of 100 is a pass
    check(paper.p3, 94, false);
    check(paper.p4, 96, true);
    check(paper.p5, 99, true);
    // p4G1: 4 values of -0.5, then 1 + 0.02 i for i = 0..95; the 50th is i = 45 -> 1.9.
    expect(paper.p4.median).toBeCloseTo(1.9, 12);
    // medianShare = 0.05 + 0.001 v; the 50th sorted is v = 49 -> 0.099.
    expect(paper.p5.median).toBeCloseTo(0.099, 12);
  });

  test("P1 band (c) has no lower bound: a 59th value below zero still passes", async () => {
    const { paper } = await report(directory(100, undefined, -0.0011)); // p95Unsat = 0.0005 - 0.0011 + 1e-5 v: the 59th is -0.00002
    expect(paper.p1.p95Unsat.high).toBeCloseTo(-0.00002, 12);
    expect(paper.p1.p95Unsat.pass).toBe(true);
    expect(paper.p1.pass).toBe(true);
  });

  test("with 99 main runs the P1 verdict is null", async () => {
    expect((await report(directory(99))).paper.p1).toBeNull();
  });

  test("IC-2 against main/0..19: no run rejects passes, a shifted P1 mean rejects", async () => {
    const same = (await report(directory(100, 0))).ic2;
    const x = Array.from({ length: 20 }, (_, i) => main(i).p1.meanU);
    expect(same.meanU).toEqual(mannWhitney(x, x, 0.01));
    expect(same.meanU.reject).toBe(false);
    expect(same.maxU.reject).toBe(false);
    expect(same.p95Unsat.reject).toBe(false);
    expect(same.pass).toBe(true);

    const shifted = (await report(directory(100, 50))).ic2;
    expect(shifted.meanU.reject).toBe(true);
    expect(shifted.maxU.reject).toBe(false);
    expect(shifted.pass).toBe(false);
  });
});

function tempDir(files: Record<string, unknown>): string {
  const dir = mkdtempSync(join(tmpdir(), "lengnick-report-"));
  for (const [name, content] of Object.entries(files)) {
    mkdirSync(join(dir, name, ".."), { recursive: true });
    writeFileSync(join(dir, name), JSON.stringify(content));
  }
  return dir;
}

describe("report: P6", () => {
  const dm = Array.from({ length: 10 }, (_, i) => 0.01 * (i + 1));
  const noise = (i: number) => 0.0005 * (i % 2 ? 1 : -1);
  const files = (priceSlope: number) =>
    Object.fromEntries(dm.map((m, i) => [`p6/${i}.json`, { dP: priceSlope * m + noise(i), dY: noise(i), dm: m }]));

  test("OLS of dP and dY on dm at 99%, passing when the price CI holds 1 within [0.9, 1.1] and the output CI holds 0 within [-0.1, 0.1]", async () => {
    const { p6 } = await report(tempDir(files(1)));
    const dP = dm.map((m, i) => m + noise(i));
    const dY = dm.map((_, i) => noise(i));
    expect(p6.price).toMatchObject(olsSlope(dm, dP, 0.99)); // slope 1.003, CI [0.983, 1.023]
    expect(p6.output).toMatchObject(olsSlope(dm, dY, 0.99)); // slope 0.003, CI [-0.017, 0.023]
    expect(p6.price.pass).toBe(true);
    expect(p6.output.pass).toBe(true);
    expect(p6.pass).toBe(true);
  });

  test("a price slope of 1.5 excludes 1 and fails", async () => {
    const { p6 } = await report(tempDir(files(1.5))); // CI [1.483, 1.523]
    expect(p6.price.pass).toBe(false);
    expect(p6.output.pass).toBe(true);
    expect(p6.pass).toBe(false);
  });
});

describe("report: P7", () => {
  // History h: d_h = recession.meanD - boom.meanD. History 5 has no boom file and is skipped.
  const pair = (h: number, rec: number, boom: number) => ({ [`p7c/${h}-recession.json`]: { D: [rec], meanD: rec }, [`p7c/${h}-boom.json`]: { D: [boom], meanD: boom } });

  test("paired one-sided t on the per-history differences, skipping a history without both files", async () => {
    const boom = [0.01, 0, 0.02, 0.01, 0];
    const d = [0.05, 0.06, 0.04, 0.07, 0.05];
    const files = Object.assign({}, ...d.map((x, h) => pair(h, x + boom[h], boom[h])), { "p7c/5-recession.json": { D: [9], meanD: 9 } });
    const { p7 } = await report(tempDir(files));
    expect(p7.n).toBe(5);
    expect(p7.positive).toBe(5);
    p7.d.forEach((x: number, h: number) => expect(x).toBeCloseTo(d[h], 12));
    expect(p7).toMatchObject({ mean: expect.closeTo(0.054, 12), df: 4 });
    expect(p7.t).toBeCloseTo(pairedT(d).t, 9); // 10.59
    expect(p7.p).toBeCloseTo(pairedT(d).p, 9); // 0.000225 < 0.01
    expect(p7.pass).toBe(true);
  });

  test("differences around zero do not pass", async () => {
    const d = [0.01, -0.02, 0, 0.03, -0.01];
    const { p7 } = await report(tempDir(Object.assign({}, ...d.map((x, h) => pair(h, x, 0)))));
    expect(p7.p).toBeCloseTo(pairedT(d).p, 9); // 0.41
    expect(p7.positive).toBe(2);
    expect(p7.pass).toBe(false);
  });
});

describe("report: P8", () => {
  const off = [-1, -0.5, 0, 0, 0.5, 1]; // six runs; the median of level + off is the level
  // [scenario, meanU level, meanUnsat level]
  const levels = (kappa15 = 15): [string, number, number][] => [
    ["base", 20, 0.002], ["kappa=0", 40, 0.002], ["kappa=5", 30, 0.002], ["kappa=15", kappa15, 0.002], ["kappa=20", 10, 0.002], ["kappa=30", 12, 0.002], ["kappa=50", 14, 0.002],
    ["theta=100000", 60, 0.05], ["theta=200000", 10, 0.02], ["theta=300000", 20, 0.003], ["theta=500000", 15, 0.002], ["theta=1000000", 10, 0.001],
    ["k=3", 80, 0.1], ["k=4", 20, 0.1], ["k=5", 20, 0.004], ["k=6", 15, 0.002], ["k=10", 10, 0.001],
  ];
  const dir = (kappa15?: number) =>
    tempDir(Object.fromEntries(off.map((o, i) => [`p8/${i}.json`, Object.fromEntries(levels(kappa15).map(([s, u, q]) => [s, { meanU: u + o, meanUnsat: q + 0.0001 * o }]))])));
  const U = (level: number) => off.map((o) => level + o);

  test("P8a: no adjacent rise rejects and the 0 to 20% decline rejects; 30 and 50% are only reported", async () => {
    const { a } = (await report(dir())).p8;
    const chain = [40, 30, 20, 15, 10]; // kappa = 0, 5, 10 (base), 15, 20
    expect(a.violations).toHaveLength(4);
    a.violations.forEach((v: object, i: number) => expect(v).toMatchObject(welchT(U(chain[i + 1]), U(chain[i]))));
    expect(a.violations.every((v: { p: number }) => !(v.p < 0.01))).toBe(true);
    expect(a.decline).toMatchObject(welchT(U(40), U(10))); // t = 24.5, p ~ 1e-10
    expect(a.pass).toBe(true);
    expect(a.medianU).toEqual({ "kappa=30": 12, "kappa=50": 14 });
  });

  test("P8a: kappa 15% above kappa 10% (30 against 20) is a rejecting violation and fails", async () => {
    const { a } = (await report(dir(30))).p8;
    expect(a.violations[2].p).toBeLessThan(0.01);
    expect(a.pass).toBe(false);
  });

  test("P8b and P8c: self-organises when median U <= 25 and median unsatisfied demand <= 0.008, with the pass rules", async () => {
    const { b, c } = (await report(dir())).p8;
    const so = (p: { selfOrganises: boolean }) => p.selfOrganises;
    // theta 0.10 fails on U (60); 0.20 on unsat (0.02); 0.30, 0.50, 0.75 (base) and 1.00 self-organise
    expect(["theta=100000", "theta=200000", "theta=300000", "theta=500000", "base", "theta=1000000"].map((s) => so(b.points[s]))).toEqual([false, false, true, true, true, true]);
    expect(b.points["theta=100000"].medianU).toBeCloseTo(60, 12);
    expect(b.points["theta=200000"].medianUnsat).toBeCloseTo(0.02, 12);
    expect(b.pass).toBe(true);
    // k = 3 fails on U (80), k = 4 on unsat (0.1); k = 5, 6, 7 (base) and 10 self-organise
    expect(["k=3", "k=4", "k=5", "k=6", "base", "k=10"].map((s) => so(c.points[s]))).toEqual([false, false, true, true, true, true]);
    expect(c.pass).toBe(true);
  });
});

describe("report: sensitivity, reported, circulation", () => {
  const flat = (x: number) => Array.from({ length: 17 }, (_, l) => x + l);
  /** A RunStats with the given overrides; the Fig 7 curves are flat(offset + scale) for the four variants. */
  function stats(o: { p1?: [number, number, number]; p2?: number; p3?: number; first?: RunStats["first1000"]; dP?: number[]; fig?: number; cuts?: [number, number, number] }): RunStats {
    const [meanU, maxU, p95Unsat] = o.p1 ?? [10, 50, 0.001];
    const f = o.fig ?? 0;
    const [c, c5, c10] = o.cuts ?? [0.5, 0.4, 0.3];
    return {
      months: 1000,
      p1: { meanU, maxU, p95Unsat },
      p2Rho: o.p2 ?? -0.1,
      p3Rho: o.p3 ?? -0.1,
      p4G1: 2,
      p5: { medianShare: 0.09, g1Share: 1 },
      reported: {
        meanV: 30, idleShare: 0.01, cutRate: c, cut5Rate: c5, cut10Rate: c10, meanPrice: 1, meanPriceWeighted: 1, minEmployment: 900, cycleLength: 50,
        fig7: { hp: { unweighted: flat(f), weighted: flat(f + 1000) }, diff: { unweighted: flat(f + 2000), weighted: flat(f + 3000) } },
        fallbacks: null,
      },
      dP: o.dP ?? [0.001],
      first1000: o.first ?? { meanU: 10, maxU: 40, p95Unsat: 0.001, p2Rho: -0.1, p3Rho: -0.1 },
    };
  }
  const SCENARIOS = ["base", ...[0, 5, 15, 20, 30, 50].map((x) => `kappa=${x}`), ...[100000, 200000, 300000, 500000, 1000000].map((x) => `theta=${x}`), ...[3, 4, 5, 6, 10].map((x) => `k=${x}`)];
  const circ = { shareByDay: [0.5, 0.6], last63: [0.5], day20BelowDay1: 0.4, conserved: true };

  function directory(withSens = true): string {
    const files: Record<string, unknown> = { "circ.json": circ };
    for (let i = 0; i < 20; i++) {
      // main/0..19: first-1000 values 1..20 (10th sorted = 10), 15 runs with P2 < 0, 12 with P3 < 0; dP pooled over the 20 runs is a
      // permutation of 0.001..0.100; Fig 7 values and cut rates rise with i
      files[`main/${i}.json`] = stats({
        first: { meanU: i + 1, maxU: 100 + i, p95Unsat: 0.001 * (i + 1), p2Rho: i < 15 ? -0.1 : 0.1, p3Rho: i < 12 ? -0.1 : 0.1 },
        dP: Array.from({ length: 5 }, (_, j) => (((5 * i + j) * 37) % 100 + 1) / 1000),
        fig: (i + 1) / 20,
        cuts: [0.05 * (i + 1), 0.005 * (i + 1), 0.0005 * (i + 1)],
      });
    }
    for (let i = 0; i < 10; i++) files[`reference/${i + 1}.json`] = stats({ fig: (i + 1) / 5 });
    if (withSens) {
      const rows = (p1: number[][], p2: number[], p3: number[]) => p1.map((p, i) => stats({ p1: p as [number, number, number], p2: p2[i], p3: p3[i], cuts: [0.1 * (i + 1), 0.01 * (i + 1), 0.001 * (i + 1)] }));
      const p1 = [[10, 50, 0.001], [12, 60, 0.002], [14, 70, 0.003], [16, 80, 0.004], [18, 90, 0.005]];
      rows(p1, [-0.1, -0.1, -0.1, 0.1, 0.1], [-0.1, -0.1, 0.1, 0.1, 0.1]).forEach((s, i) => { files[`sens-S1/${i}.json`] = s; files[`sens-S9/${i}.json`] = s; });
    }
    if (withSens) {
      // sens-S3 runs carry the S3 statistics (R4): five values each, median = 3rd sorted
      const s3 = [[-0.3, -0.5, 0.1, -0.2], [-0.2, -0.4, 0.2, -0.2], [-0.1, -0.3, 0.3, -0.2], [0.1, -0.2, -0.1, -0.2], [0.2, 0.1, 0.4, -0.2]];
      s3.forEach(([p2Weighted, p2Delta3, p2Delta12, p3End], i) => { files[`sens-S3/${i}.json`] = { ...stats({}), s3: { p2Weighted, p2Delta3, p2Delta12, p3End } }; });
    }
    for (let i = 0; i < 3; i++) files[`p8/${i}.json`] = Object.fromEntries(SCENARIOS.map((s) => [s, s === "k=10" ? { meanU: 10 + (i - 1), meanUnsat: 0.001 + 0.0001 * (i - 1) } : { meanU: 20, meanUnsat: 0.002 }]));
    return tempDir(files);
  }

  test("sensitivity: medians and sign counts beside main/0..19's first 1000 months, S9 also beside k = 10", async () => {
    const { sensitivity: s } = await report(directory());
    // n = 5: medians are the 3rd values; P2 < 0 in 3 runs, P3 < 0 in 2
    expect(s["sens-S1"]).toMatchObject({ n: 5, meanU: 14, maxU: 70, p2Negative: 3, p3Negative: 2 });
    expect(s["sens-S1"].p95Unsat).toBeCloseTo(0.003, 12);
    // main first-1000 over 20 runs: 10th sorted values 10, 109, 0.01; sign counts 15 and 12
    expect(s["sens-S1"].main).toMatchObject({ n: 20, meanU: 10, maxU: 109, p2Negative: 15, p3Negative: 12 });
    expect(s["sens-S1"].main.p95Unsat).toBeCloseTo(0.01, 12);
    expect(s["sens-S1"]).not.toHaveProperty("p8k10");
    expect(s["sens-S9"].p8k10.medianU).toBeCloseTo(10, 12); // runs 9, 10, 11
    expect(s["sens-S9"].p8k10.medianUnsat).toBeCloseTo(0.001, 12);
    expect(s["sens-S1"].verdict).toBeNull(); // five runs, not 20: no verdict (R7 tests the 20-run cases)
  });

  test("sens-S3 adds the median and the negative count of its four S3 statistics; every sensitivity point adds cut-rate medians (R4)", async () => {
    const { sensitivity: sens } = await report(directory());
    expect(sens["sens-S3"].s3).toMatchObject({
      p2Weighted: { median: -0.1, negative: 3 },
      p2Delta3: { median: -0.3, negative: 4 },
      p2Delta12: { median: 0.2, negative: 1 },
      p3End: { median: -0.2, negative: 5 },
    });
    expect(sens["sens-S1"]).not.toHaveProperty("s3");
    // cutRate 0.1..0.5, cut5Rate 0.01..0.05, cut10Rate 0.001..0.005 over 5 runs: the 3rd
    for (const point of ["sens-S1", "sens-S9"]) {
      expect(sens[point].cutMedians.cutRate).toBeCloseTo(0.3, 12);
      expect(sens[point].cutMedians.cut5Rate).toBeCloseTo(0.03, 12);
      expect(sens[point].cutMedians.cut10Rate).toBeCloseTo(0.003, 12);
    }
    expect(sens["sens-S3"].cutMedians.cutRate).toBeCloseTo(0.5, 12); // default stats
  });

  test("reported: pooled price-change percentiles, Fig 7 median and 5th/95th percentile per lag, cut-rate medians", async () => {
    const { reported: r } = await report(directory());
    // 100 pooled values, 0.001..0.100: 1st percentile = rank 1, 99th = rank 99
    expect(r.dP.p1).toBeCloseTo(0.001, 12);
    expect(r.dP.p99).toBeCloseTo(0.099, 12);
    // Variant offsets 0, 1000, 2000, 3000 and lag index l add l. Main: run i has (i+1)/20, so sorted 0.05..1.0: median (10th) 0.5, p5 (1st) 0.05, p95 (19th) 0.95.
    // Reference: (i+1)/5, 0.2..2.0: median 1.0, p5 0.2, p95 2.0.
    const variants = { hp: { unweighted: 0, weighted: 1000 }, diff: { unweighted: 2000, weighted: 3000 } } as const;
    for (const [kind, v] of Object.entries(variants))
      for (const [weight, off] of Object.entries(v))
        for (const l of [0, 8, 16]) {
          const m = r.fig7.main[kind][weight][l];
          expect([m.median, m.p5, m.p95].map((x: number) => +x.toFixed(9))).toEqual([off + l + 0.5, off + l + 0.05, off + l + 0.95].map((x) => +x.toFixed(9)));
          const q = r.fig7.reference[kind][weight][l];
          expect([q.median, q.p5, q.p95].map((x: number) => +x.toFixed(9))).toEqual([off + l + 1, off + l + 0.2, off + l + 2].map((x) => +x.toFixed(9)));
        }
    expect(r.fig7.main.hp.unweighted).toHaveLength(17);
    // cutRate 0.05..1.0, cut5Rate 0.005..0.10, cut10Rate 0.0005..0.010 over 20 runs: 10th sorted
    expect(r.cutMedians.cutRate).toBeCloseTo(0.5, 12);
    expect(r.cutMedians.cut5Rate).toBeCloseTo(0.05, 12);
    expect(r.cutMedians.cut10Rate).toBeCloseTo(0.005, 12);
  });

  test("circulation is circ.json as written, and a family absent from the directory is absent from the results", async () => {
    const full = await report(directory());
    expect(full.circulation).toEqual(circ);
    expect("sensitivity" in (await report(directory(false)))).toBe(false);
  });
});

describe("compare.ts command line", () => {
  const SCRIPT = new URL("./compare.ts", import.meta.url).pathname;
  const FIXTURE_PATH = FIXTURE.pathname;
  const run = (...args: string[]) => spawnSync("node", [SCRIPT, ...args], { encoding: "utf8", maxBuffer: 2 ** 28 });
  const viaJson = (x: unknown) => JSON.parse(JSON.stringify(x));

  test("reduce main prints the reduced run; the default burn-in of 1,000 months refuses the 120-month fixture", async () => {
    const r = run("reduce", "main", FIXTURE_PATH, "--burn-in", "20");
    expect(r.status).toBe(0);
    expect(JSON.parse(r.stdout)).toEqual(viaJson(await reduce(BURN_IN)));
    const short = run("reduce", "main", FIXTURE_PATH);
    expect(short.status).not.toBe(0);
    expect(short.stderr).toMatch(/burn-in/i);
  });

  test("reference <seed> simulates burn-in - 1 and one more month, then reduces with burn-in 1", async () => {
    const r = run("reference", "1", "--burn-in", "20", "--months", "100");
    expect(r.status).toBe(0);
    const records = simulate({ start: "ic1", seed: 1, burnIn: 19, months: 101 });
    expect(JSON.parse(r.stdout)).toEqual(viaJson(await reduceMonths(referenceMonths(records), { burnIn: 1 })));
  });

  test("--report writes the results to --out; without it the target is docs/docking/lengnick-2013/results.json", async () => {
    const dir = tempDir({ "circ.json": { shareByDay: [0.5], last63: [0.5], day20BelowDay1: 0, conserved: true } });
    const out = join(dir, "out.json");
    const r = run("--report", dir, "--out", out);
    expect(r.status).toBe(0);
    expect(JSON.parse(readFileSync(out, "utf8"))).toEqual(viaJson(await report(dir)));
    expect(DEFAULT_RESULTS.endsWith("/docs/docking/lengnick-2013/results.json")).toBe(true);
  });

  test("an unknown command exits non-zero and prints the usage", () => {
    const r = run("frobnicate");
    expect(r.status).not.toBe(0);
    expect(r.stderr).toMatch(/usage/i);
  });

  test("reduce dispatches on the kind: p8 reduces a tiny runner document; an unknown kind prints the usage", async () => {
    const rows = ["base", "kappa=0"].flatMap((scenario, s) =>
      [10, 20, 30].flatMap((u, i) => [
        { metric: "unemployed_end", scenario, seed: 5, tick: 21 * (i + 1), value: u + s },
        { metric: "sales_goods", scenario, seed: 5, tick: 21 * (i + 1), value: 50 },
        { metric: "planned", scenario, seed: 5, tick: 21 * (i + 1), value: 100 * 65_536 },
      ]));
    const dir = tempDir({ "doc.json": { metadata: {}, note: "", rows, summaries: {} } });
    const r = run("reduce", "p8", join(dir, "doc.json"), "--burn-in", "1");
    expect(r.status).toBe(0);
    async function* again() { yield* rows; }
    expect(JSON.parse(r.stdout)).toEqual(viaJson(await reduceP8(again(), { burnIn: 1 })));
    const bad = run("reduce", "nonsense", join(dir, "doc.json"));
    expect(bad.status).not.toBe(0);
    expect(bad.stderr).toMatch(/usage/i);
  });
});

describe("one run per reduction, and whole documents only (review R3)", () => {
  type R = { metric: string; scenario: string; seed: number; tick: number; value: unknown };
  const fixtureRows = whole.rows as R[];
  /** The fixture's rows with those after month 2 moved to another seed or scenario. */
  const tail = (change: Partial<R>) => fixtureRows.map((r) => (r.tick > 42 ? { ...r, ...change } : r));
  async function* stream(rows: R[]) { yield* rows; }
  const drain = async (x: Promise<unknown> | AsyncIterable<unknown>) => {
    if (Symbol.asyncIterator in (x as object)) for await (const _ of x as AsyncIterable<unknown>) void _;
    else await x;
  };
  const P7H = { burnIn: 3, months: 20, skip: 4 };
  const reducers: [string, (rows: R[]) => Promise<unknown> | AsyncIterable<unknown>, boolean][] = [
    ["engineMonths", (r) => engineMonths(stream(r)), true],
    ["reduceP7h", (r) => reduceP7h(stream(r), P7H), true],
    ["reduceCirc", (r) => reduceCirc(stream(r), { days: 21, burnInMonths: 1, total: 1, lastMonths: 1, lateDay: 20, earlyDay: 1 }), true],
    ["reduceP6", (r) => reduceP6(stream(r), { shockTick: 105, last: 3 }), false],
  ];

  test.each(reducers)("%s rejects rows from a second seed", async (_name, run) => {
    await expect(drain(run(tail({ seed: 99 })))).rejects.toThrow(/seed/i);
  });

  test.each(reducers.filter(([, , single]) => single))("%s rejects rows from a second scenario", async (_name, run) => {
    await expect(drain(run(tail({ scenario: "other" })))).rejects.toThrow(/scenario/i);
  });

  test("reduceP6 rejects a scenario other than base and drop", async () => {
    const rows = fixtureRows.map((r) => ({ ...r, scenario: "other" }));
    await expect(reduceP6(stream(rows), { shockTick: 105, last: 3 })).rejects.toThrow(/scenario/i);
  });

  test("readRows throws when the stream ends inside the document, mid-row or right after a complete row", async () => {
    const text = gunzipSync(readFileSync(FIXTURE)).toString();
    const rowsAt = text.indexOf('"rows":[') + '"rows":['.length;
    const afterFirstRow = text.indexOf("},", rowsAt) + 1; // a complete row, before its comma
    for (const end of [afterFirstRow, rowsAt + 1_000, text.trimEnd().length - 1]) {
      await expect(collect(readRows(Readable.from([Buffer.from(text.slice(0, end))])))).rejects.toThrow(/truncated|unexpected end|incomplete/i);
    }
  });
});

describe("report: NaN and run length (review R5)", () => {
  const off = [-1, -0.5, 0, 0, 0.5, 1];
  const SCEN = ["base", ...[0, 5, 15, 20, 30, 50].map((x) => `kappa=${x}`), ...[100000, 200000, 300000, 500000, 1000000].map((x) => `theta=${x}`), ...[3, 4, 5, 6, 10].map((x) => `k=${x}`)];
  const level: Record<string, number> = { base: 20, "kappa=0": 40, "kappa=5": 30, "kappa=15": 10, "kappa=20": 10 };
  // kappa=15 and kappa=20 are constant and equal: their Welch comparison is 0/0 (NaN).
  const constant = new Set(["kappa=15", "kappa=20"]);

  test("P8a fails, and shows the NaN, when a comparison has no variance on either side", async () => {
    const dir = tempDir(Object.fromEntries(off.map((o, i) => [`p8/${i}.json`, Object.fromEntries(SCEN.map((s) => [s, { meanU: (level[s] ?? 20) + (constant.has(s) ? 0 : o), meanUnsat: 0.002 }]))])));
    const { a } = (await report(dir)).p8;
    expect(a.violations[3].p).toBeNaN(); // (kappa 15, kappa 20)
    expect(a.decline.p).toBeLessThan(0.01); // kappa 0 against 20: a real rejection, so only the NaN can fail the verdict
    expect(a.pass).toBe(false);
  });

  const statsFile = (months: number) => ({
    months, p1: { meanU: 10, maxU: 50, p95Unsat: 0.001 }, p2Rho: -0.1, p3Rho: -0.1, p4G1: 2, p5: { medianShare: 0.09, g1Share: 1 },
    reported: { meanV: 30, idleShare: 0.01, cutRate: 0.5, cut5Rate: 0.4, cut10Rate: 0.3, meanPrice: 1, meanPriceWeighted: 1, minEmployment: 900, cycleLength: 50,
      fig7: { hp: { unweighted: Array(17).fill(0), weighted: Array(17).fill(0) }, diff: { unweighted: Array(17).fill(0), weighted: Array(17).fill(0) } }, fallbacks: null },
    dP: [0.001], first1000: { meanU: 10, maxU: 40, p95Unsat: 0.001, p2Rho: -0.1, p3Rho: -0.1 },
  });
  const files = (mainMonths: (i: number) => number) => ({
    ...Object.fromEntries(Array.from({ length: 4 }, (_, i) => [`main/${i}.json`, statsFile(mainMonths(i))])),
    ...Object.fromEntries(Array.from({ length: 4 }, (_, i) => [`reference/${i + 1}.json`, statsFile(6000)])),
  });

  test("Results.months records each family's run length", async () => {
    expect((await report(tempDir(files(() => 6000)))).months).toEqual({ main: 6000, reference: 6000 });
  });

  test("a main or reference run with p4G1 null is refused, not ranked as 0", async () => {
    const withNull = (family: "main" | "reference") => {
      const f: Record<string, unknown> = files(() => 6000);
      const key = family === "main" ? "main/2.json" : "reference/3.json";
      f[key] = { ...statsFile(6000), p4G1: null };
      return tempDir(f);
    };
    await expect(report(withNull("main"))).rejects.toThrow(/p4G1/);
    await expect(report(withNull("reference"))).rejects.toThrow(/p4G1/);
  });

  test("a family whose runs disagree on months is refused", async () => {
    await expect(report(tempDir(files((i) => (i === 3 ? 1000 : 6000))))).rejects.toThrow(/months/i);
  });
});

describe("report: sensitivity verdict (review R7, amendment 2026-12-29 third)", () => {
  const run = (o: { meanU?: number; maxU?: number; p95?: number; p2: number; p3: number }): RunStats => ({
    months: 1000,
    p1: { meanU: o.meanU ?? 10, maxU: o.maxU ?? 50, p95Unsat: o.p95 ?? 0.0005 },
    p2Rho: o.p2, p3Rho: o.p3, p4G1: 2, p5: { medianShare: 0.09, g1Share: 1 },
    reported: { meanV: 30, idleShare: 0.01, cutRate: 0.5, cut5Rate: 0.4, cut10Rate: 0.3, meanPrice: 1, meanPriceWeighted: 1, minEmployment: 900, cycleLength: 50,
      fig7: { hp: { unweighted: Array(17).fill(0), weighted: Array(17).fill(0) }, diff: { unweighted: Array(17).fill(0), weighted: Array(17).fill(0) } }, fallbacks: null },
    dP: [0.001],
    first1000: { meanU: o.meanU ?? 10, maxU: o.maxU ?? 50, p95Unsat: o.p95 ?? 0.0005, p2Rho: o.p2, p3Rho: o.p3 },
  });
  // Negative counts out of n runs: the first `neg` runs have rho < 0.
  const point = (n: number, p2Neg: number, p3Neg: number, outlier = false) =>
    Array.from({ length: n }, (_, i) => run({ p2: i < p2Neg ? -0.1 : 0.1, p3: i < p3Neg ? -0.1 : 0.1, ...(outlier && i === n - 1 ? { meanU: 100, maxU: 200, p95: 0.5 } : {}) }));
  const withPoint = (files: Record<string, unknown>, label: string, runs: RunStats[]) => runs.forEach((r, i) => { files[`${label}/${i}.json`] = r; });

  test("outcomes by the nearest-rank median and the 19-of-20 sign rule, beside main's; the verdict is same, differs, or null", async () => {
    const files: Record<string, unknown> = {};
    withPoint(files, "main", point(20, 20, 19)); // main: all five pass (P3 in exactly 19)
    withPoint(files, "sens-S1", point(20, 19, 19, true)); // one wild run does not move the median: same
    withPoint(files, "sens-S2", point(20, 20, 18)); // P3 in 18 of 20: fails where main passes
    withPoint(files, "sens-S4", point(19, 19, 19)); // 19 runs: P2 and P3 undefined
    const { sensitivity: s } = await report(tempDir(files));
    const allTrue = { p1a: true, p1b: true, p1c: true, p2: true, p3: true };
    expect(s["sens-S1"].main.outcomes).toEqual(allTrue);
    expect(s["sens-S1"].outcomes).toEqual(allTrue);
    expect(s["sens-S1"].verdict).toBe("same");
    expect(s["sens-S2"].outcomes).toEqual({ ...allTrue, p3: false });
    expect(s["sens-S2"].verdict).toBe("differs");
    expect(s["sens-S4"].outcomes).toEqual({ ...allTrue, p2: null, p3: null });
    expect(s["sens-S4"].verdict).toBeNull();
  });

  test("a P1 median outside its band fails that outcome: meanU 20 is above 16, maxU 20 below 30, p95 0.002 above 0.001", async () => {
    const files: Record<string, unknown> = {};
    withPoint(files, "main", point(20, 20, 20));
    for (const [label, over] of [["sens-S1", { meanU: 20 }], ["sens-S2", { maxU: 20 }], ["sens-S3", { p95: 0.002 }]] as const)
      withPoint(files, label, Array.from({ length: 20 }, () => run({ p2: -0.1, p3: -0.1, ...over })));
    const { sensitivity: s } = await report(tempDir(files));
    expect(s["sens-S1"].outcomes).toMatchObject({ p1a: false, p1b: true, p1c: true });
    expect(s["sens-S2"].outcomes).toMatchObject({ p1a: true, p1b: false, p1c: true });
    expect(s["sens-S3"].outcomes).toMatchObject({ p1a: true, p1b: true, p1c: false });
    expect(s["sens-S1"].verdict).toBe("differs");
  });
});

describe("readRows without a rows array (review R8)", () => {
  for (const [name, text] of [["empty input", ""], ["a document with no rows key", '{"metadata":{},"note":"","summaries":{}}']] as const) {
    test(`throws on ${name}`, async () => {
      await expect(collect(readRows(Readable.from([Buffer.from(text)])))).rejects.toThrow(/no rows|empty|truncated/i);
    });
  }
});
