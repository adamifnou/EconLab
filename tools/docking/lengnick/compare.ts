// Lengnick comparison tooling (ticket 100; protocol docs/docking/lengnick-2013.md §7,
// amendment 2026-12-29 second). The runner's output is one JSON object whose "rows"
// array is too big to hold, so readRows streams it and yields one parsed row at a time.
//
// Usage:
//   node compare.ts reduce <main|ic2|sens|p6|p7h|p7c|p8|circ> <runner output, .gz allowed> [--burn-in N]
//   node compare.ts reference <seed> [--burn-in N] [--months M]
//   node compare.ts --report <dir of reduced runs> [--out <file>]

import { createReadStream, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createGunzip } from "node:zlib";
import { simulate, type MonthRecord } from "./reference.ts";
import { G1Accumulator, clopperPearson, crossCorrelogram, cycleLength, g1, hodgesLehmann, hpCycle, mannWhitney, mean, middleBand, olsSlope, pairedT, percentile, spearman, varghaDelaney, welchT } from "./stats.ts";

// shortcut: each row must be an object or array, not a bare scalar; upgrade if the runner ever emits those.
export async function* readRows(stream: AsyncIterable<Buffer | string>): AsyncIterable<unknown> {
  const decoder = new TextDecoder();
  let depth = 0; // open { and [ outside strings
  let inString = false;
  let escaped = false;
  let key = ""; // the string being read directly inside the top-level object, closing quote included
  let lastKey = ""; // the last such string: the key of the value that follows
  let rowsDepth = 0; // depth inside the "rows" array, 0 while outside it
  let row = "";
  let opened = false; // the "rows" array has been seen

  function* scan(text: string): Generator<unknown> {
    for (const c of text) {
      const inRow = rowsDepth > 0 && depth > rowsDepth;
      if (inString) {
        if (inRow) row += c;
        else if (depth === 1) key += c;
        if (escaped) escaped = false;
        else if (c === "\\") escaped = true;
        else if (c === '"') {
          inString = false;
          if (depth === 1) lastKey = key.slice(0, -1);
        }
        continue;
      }
      const open = c === "{" || c === "[";
      const close = c === "}" || c === "]";
      if (c === '"') {
        inString = true;
        key = "";
      }
      if (inRow || (open && depth === rowsDepth && rowsDepth > 0)) row += c;
      if (open && depth === 1 && c === "[" && lastKey === "rows") {
        rowsDepth = 2;
        opened = true;
      }
      if (open) depth++;
      if (close) depth--;
      if (close && rowsDepth > 0) {
        if (depth === rowsDepth) {
          yield JSON.parse(row);
          row = "";
        } else if (depth < rowsDepth) rowsDepth = 0;
      }
    }
  }

  for await (const chunk of stream) {
    yield* scan(typeof chunk === "string" ? chunk : decoder.decode(chunk, { stream: true }));
  }
  if (depth !== 0) throw new Error("the runner's output is truncated: the stream ended inside the document");
  if (!opened) throw new Error("the runner's output has no rows array");
}

/** One simulated month, the common shape of the engine's rows and the reference model's records. */
export interface Month {
  uStart: number;
  uEnd: number;
  v: number;
  price: number; // unweighted price index
  priceWeighted: number;
  demand?: number[]; // firm sizes by demand; fed straight into a G1Accumulator, not kept; absent when the run records none
  share: number; // price changers / firms
  unsat: number;
  idle: number; // firms with no employees
  firms: number;
  cuts: number;
  cuts5: number;
  cuts10: number;
  fallbacks: number | null; // reference model only
  vEnd?: number | null; // vacancies at month end (the S3 variant); engine only
}

type Tick = { scenario: string; seed: number; tick: number; values: Map<string, number | number[]> };
type LongRow = { metric: string; tick: number; value: number | number[]; scenario?: string; seed?: number };

/** A guard for reductions of one run: throws when a tick's seed or scenario differs from the first one seen. */
function oneRun(): (tick: Tick) => void {
  let first: Tick | undefined;
  return (t) => {
    first ??= t;
    if (t.seed !== first.seed) throw new Error(`rows of a second seed (${t.seed}, after ${first.seed}): one run per reduction`);
    if (t.scenario !== first.scenario) throw new Error(`rows of a second scenario ("${t.scenario}", after "${first.scenario}"): one run per reduction`);
  };
}

/** Groups the runner's long rows into one entry per (scenario, seed, tick); the rows of one tick arrive together, so one tick is held at a time. */
export async function* groupTicks(rows: AsyncIterable<unknown>): AsyncIterable<Tick> {
  let cur: Tick | undefined;
  for await (const r of rows as AsyncIterable<LongRow>) {
    const scenario = r.scenario ?? "";
    const seed = r.seed ?? 0;
    if (cur && (cur.tick !== r.tick || cur.scenario !== scenario || cur.seed !== seed)) {
      yield cur;
      cur = undefined;
    }
    cur ??= { scenario, seed, tick: r.tick, values: new Map() };
    cur.values.set(r.metric, r.value);
  }
  if (cur) yield cur;
}

/** Share of planned purchases not made (ticket 67 decision 5): sales_goods is in milli-goods, planned in milli-goods times 65,536; nothing planned counts as 0. */
const unsatisfied = (salesGoods: number, planned: number) => (planned === 0 ? 0 : 1 - (salesGoods * 65536) / planned);

/** Groups the runner's long rows by tick into months. */
export async function* engineMonths(rows: AsyncIterable<unknown>): AsyncIterable<Month> {
  const guard = oneRun();
  for await (const group of groupTicks(rows)) {
    guard(group);
    const { values } = group;
    const n = (k: string) => values.get(k) as number;
    const price = n("price_index.mean");
    const planned = n("planned");
    yield {
      uStart: n("unemployed_start"),
      uEnd: n("unemployed_end"),
      v: n("vacancies"),
      price,
      priceWeighted: n("sales_goods") === 0 ? price : n("sales_money") / n("sales_goods"),
      demand: values.get("firm_size") as number[],
      share: n("price_changed") / n("firms"),
      unsat: unsatisfied(n("sales_goods"), planned),
      idle: n("idle_firms"),
      firms: n("firms"),
      cuts: n("wage_cuts"),
      cuts5: n("cuts_5pct"),
      cuts10: n("cuts_10pct"),
      fallbacks: null,
      vEnd: (values.get("vacancies_end") as number | undefined) ?? null,
    };
  }
}

/** S3 (protocol amendment 2026-12-29, third): P2 on other price changes, P3 with V at month end. Lags reach back into the burn-in. */
function s3Statistics(kept: Month[], price: number[], priceW: number[], burnIn: number): NonNullable<RunStats["s3"]> {
  if (burnIn < 12) throw new Error(`burn-in ${burnIn} is below 12: the S3 statistics need the prices 12 months before the first measured month`);
  const uEnd = kept.map((m) => m.uEnd);
  const change = (p: number[], lag: number) => kept.map((_, k) => p[burnIn + k] / p[burnIn + k - lag] - 1); // p is 0-based: month burnIn + 1 + k is p[burnIn + k]
  return {
    p2Weighted: spearman(change(priceW, 1), uEnd),
    p2Delta3: spearman(change(price, 3), uEnd),
    p2Delta12: spearman(change(price, 12), uEnd),
    p3End: spearman(kept.map((m) => m.vEnd!), uEnd),
  };
}

/** The reference model's records as months; the same reducer then gives both sources' statistics. */
export function* referenceMonths(records: MonthRecord[]): Iterable<Month> {
  for (const r of records) {
    const cutsAt = (min: number) => r.emergencyCuts.filter((c) => (c.from - c.to) / c.from >= min).length;
    yield {
      uStart: r.unemployedStart,
      uEnd: r.unemployedEnd,
      v: r.vacancies,
      price: r.priceIndex,
      priceWeighted: r.priceIndexWeighted,
      demand: r.firmDemand,
      share: r.priceChangeShare,
      unsat: r.unsatisfiedDemand,
      idle: r.firmSizes.filter((n) => n === 0).length,
      firms: r.firmSizes.length,
      cuts: r.emergencyCuts.length,
      cuts5: cutsAt(0.05),
      cuts10: cutsAt(0.1),
      fallbacks: r.fallbacks,
    };
  }
}

export interface RunStats {
  months: number;
  p1: { meanU: number; maxU: number; p95Unsat: number };
  p2Rho: number;
  p3Rho: number;
  p4G1: number | null; // null when the run records no firm sizes
  p5: { medianShare: number; g1Share: number };
  s3: { p2Weighted: number; p2Delta3: number; p2Delta12: number; p3End: number } | null; // null unless the months carry vEnd
  reported: {
    meanV: number;
    idleShare: number;
    cutRate: number;
    cut5Rate: number;
    cut10Rate: number;
    meanPrice: number;
    meanPriceWeighted: number;
    minEmployment: number;
    cycleLength: number;
    fig7: { hp: { unweighted: number[]; weighted: number[] }; diff: { unweighted: number[]; weighted: number[] } };
    fallbacks: number | null;
  };
  dP: number[];
  first1000: { meanU: number; maxU: number; p95Unsat: number; p2Rho: number; p3Rho: number };
}

const sum = (x: readonly number[]) => x.reduce((a, b) => a + b, 0);

/**
 * Reduces months to the run's statistics. The first burnIn months are dropped, but the last of them
 * supplies the base price of the first change in price (so burnIn >= 1).
 */
export async function reduceMonths(months: Iterable<Month> | AsyncIterable<Month>, { burnIn }: { burnIn: number }): Promise<RunStats> {
  if (!(burnIn >= 1)) throw new Error(`burn-in ${burnIn} is below 1: the last burn-in month gives the base price of the first change`);
  const sizes = new G1Accumulator();
  let sized = false;
  const kept: Month[] = [];
  let basePrice = NaN;
  const allPrice: number[] = []; // every month's prices, for the S3 lags
  const allPriceW: number[] = [];
  let i = 0;
  for await (const m of months) {
    i++;
    allPrice.push(m.price);
    allPriceW.push(m.priceWeighted);
    if (i < burnIn) continue;
    if (i === burnIn) {
      basePrice = m.price;
      continue;
    }
    for (const d of m.demand ?? []) {
      sizes.add(d);
      sized = true;
    }
    kept.push({ ...m, demand: [] });
  }
  if (kept.length === 0) throw new Error(`burn-in ${burnIn} leaves no months to measure (the run has ${i})`);
  const col = (f: (m: Month) => number) => kept.map(f);
  const uEnd = col((m) => m.uEnd);
  const uStart = col((m) => m.uStart);
  const v = col((m) => m.v);
  const price = col((m) => m.price);
  const priceW = col((m) => m.priceWeighted);
  const unsat = col((m) => m.unsat);
  const share = col((m) => m.share);
  const dP = price.map((p, k) => p / (k === 0 ? basePrice : price[k - 1]) - 1);
  const firms = sum(col((m) => m.firms));
  const s3 = kept[0].vEnd == null ? null : s3Statistics(kept, allPrice, allPriceW, burnIn);

  const quarters = (x: number[]) => Array.from({ length: Math.floor(x.length / 3) }, (_, q) => x.slice(3 * q, 3 * q + 3));
  const logOutput = quarters(uEnd).map((q) => Math.log(sum(q.map((u) => 63 * (1000 - u)))));
  const diff = (x: number[]) => x.slice(1).map((a, k) => a - x[k]);
  const fig7 = (p: number[]) => {
    const lp = quarters(p).map((q) => Math.log(mean(q)));
    return { hp: crossCorrelogram(hpCycle(logOutput, 1600), hpCycle(lp, 1600), 8), diff: crossCorrelogram(diff(logOutput), diff(lp), 8) };
  };
  const fu = fig7(price);
  const fw = fig7(priceW);

  const w = Math.min(1000, kept.length);
  return {
    months: kept.length,
    p1: { meanU: mean(uEnd), maxU: Math.max(...uEnd), p95Unsat: percentile(unsat, 95) },
    p2Rho: spearman(dP, uEnd),
    p3Rho: spearman(v, uStart),
    p4G1: sized ? sizes.g1() : null,
    p5: { medianShare: percentile(share, 50), g1Share: g1(share) },
    s3,
    reported: {
      meanV: mean(v),
      idleShare: sum(col((m) => m.idle)) / firms,
      cutRate: sum(col((m) => m.cuts)) / firms,
      cut5Rate: sum(col((m) => m.cuts5)) / firms,
      cut10Rate: sum(col((m) => m.cuts10)) / firms,
      meanPrice: mean(price),
      meanPriceWeighted: mean(priceW),
      minEmployment: 1000 - Math.max(...uEnd),
      cycleLength: cycleLength(uEnd, 5, Math.min(500, Math.floor(kept.length / 2))),
      fig7: { hp: { unweighted: fu.hp, weighted: fw.hp }, diff: { unweighted: fu.diff, weighted: fw.diff } },
      fallbacks: kept.some((m) => m.fallbacks !== null) ? sum(col((m) => m.fallbacks ?? 0)) : null,
    },
    dP,
    first1000: {
      meanU: mean(uEnd.slice(0, w)),
      maxU: Math.max(...uEnd.slice(0, w)),
      p95Unsat: percentile(unsat.slice(0, w), 95),
      p2Rho: spearman(dP.slice(0, w), uEnd.slice(0, w)),
      p3Rho: spearman(v.slice(0, w), uStart.slice(0, w)),
    },
  };
}

/** P6: the drop scenario's last months against the base scenario's, and the money issued one month after the shock. */
export async function reduceP6(rows: AsyncIterable<unknown>, { shockTick = 21_000, last = 60 } = {}): Promise<{ dP: number; dY: number; dm: number }> {
  const window: Record<string, { price: number[]; output: number[] }> = {};
  const issued = new Map<number, number>();
  let seed: number | undefined;
  for await (const { scenario, seed: s, tick, values } of groupTicks(rows)) {
    seed ??= s;
    if (s !== seed) throw new Error(`rows of a second seed (${s}, after ${seed}): P6 is one seed`);
    if (scenario !== "base" && scenario !== "drop") throw new Error(`P6 has scenarios base and drop, not "${scenario}"`);
    const w = (window[scenario] ??= { price: [], output: [] });
    w.price.push(values.get("price_index.mean") as number);
    w.output.push(63 * (1000 - (values.get("unemployed_end") as number)));
    if (w.price.length > last) {
      w.price.shift();
      w.output.shift();
    }
    if (scenario === "drop" && (tick === shockTick || tick === shockTick + 21)) issued.set(tick, values.get("issued") as number);
  }
  const { base, drop } = window;
  return {
    dP: mean(drop.price) / mean(base.price) - 1,
    dY: mean(drop.output) / mean(base.output) - 1,
    dm: issued.get(shockTick + 21)! / issued.get(shockTick)! - 1,
  };
}

/** P7 history: the first recession (E at or below its 10th percentile) and boom (at or above the 90th) after `skip` months, as absolute ticks. */
export async function reduceP7h(
  rows: AsyncIterable<unknown>,
  { burnIn = 1000, months = 600, skip = 60 } = {},
): Promise<{ recessionTick: number | null; boomTick: number | null }> {
  const employment: number[] = [];
  let seen = 0;
  const guard = oneRun();
  for await (const group of groupTicks(rows)) {
    guard(group);
    const { values } = group;
    if (seen++ >= burnIn && employment.length < months) employment.push(1000 - (values.get("unemployed_end") as number));
  }
  const first = (hit: (e: number) => boolean) => {
    const t = employment.findIndex((e, i) => i >= skip && hit(e));
    return t < 0 ? null : (burnIn + t + 1) * 21;
  };
  const p10 = percentile(employment, 10);
  const p90 = percentile(employment, 90);
  return { recessionTick: first((e) => e <= p10), boomTick: first((e) => e >= p90) };
}

/** P7 response: per seed, the drop run's mean output over its first `months` months against the base run's, minus the base, and the mean over seeds. */
export async function reduceP7c(rows: AsyncIterable<unknown>, { months = 36 } = {}): Promise<{ D: number[]; meanD: number }> {
  const base = new Map<number, number[]>(); // seed -> first `months` base outputs, in order of first appearance
  const drop = new Map<number, number[]>();
  for await (const { scenario, seed, values } of groupTicks(rows)) {
    const runs = scenario === "base" ? base : drop;
    const y = runs.get(seed) ?? [];
    runs.set(seed, y);
    if (y.length < months) y.push(63 * (1000 - (values.get("unemployed_end") as number)));
  }
  const D = [...base].map(([seed, b]) => mean(drop.get(seed)!) / mean(b) - 1);
  return { D, meanD: mean(D) };
}

/** P8: per scenario, mean unemployment and mean unsatisfied demand over the months after the burn-in. */
export async function reduceP8(rows: AsyncIterable<unknown>, { burnIn = 1000 } = {}): Promise<Record<string, { meanU: number; meanUnsat: number }>> {
  const seen = new Map<string, number>(); // months so far per (scenario, seed)
  const acc: Record<string, { u: number; unsat: number; n: number }> = {};
  for await (const { scenario, seed, values } of groupTicks(rows)) {
    const key = `${scenario}\0${seed}`;
    const month = (seen.get(key) ?? 0) + 1;
    seen.set(key, month);
    if (month <= burnIn) continue;
    const a = (acc[scenario] ??= { u: 0, unsat: 0, n: 0 });
    a.u += values.get("unemployed_end") as number;
    a.unsat += unsatisfied(values.get("sales_goods") as number, values.get("planned") as number);
    a.n++;
  }
  return Object.fromEntries(Object.entries(acc).map(([k, a]) => [k, { meanU: a.u / a.n, meanUnsat: a.unsat / a.n }]));
}

/** Circulation of money: households' share of all money by day of the month after the burn-in, the last months' shares, and whether the total was conserved throughout. */
export async function reduceCirc(
  rows: AsyncIterable<unknown>,
  { days = 21, burnInMonths = 1000, total = 106_000 * 10 ** 9, lastMonths = 3, lateDay = 20, earlyDay = 1 } = {},
): Promise<{ shareByDay: number[]; last63: number[]; day20BelowDay1: number; conserved: boolean }> {
  const byDay = Array.from({ length: days }, () => ({ sum: 0, n: 0 }));
  const last63: number[] = [];
  let conserved = true;
  let early = 0; // households' money on earlyDay of the current month
  let below = 0;
  let measuredMonths = 0;
  const guard = oneRun();
  for await (const group of groupTicks(rows)) {
    guard(group);
    const { tick, values } = group;
    const h = values.get("money_households") as number;
    const f = values.get("money_firms") as number;
    if (h + f !== total) conserved = false;
    if (Math.floor((tick - 1) / days) < burnInMonths) continue;
    const day = ((tick - 1) % days) + 1;
    const share = h / (h + f);
    byDay[day - 1].sum += share;
    byDay[day - 1].n++;
    last63.push(share);
    if (last63.length > lastMonths * days) last63.shift();
    if (day === earlyDay) early = h;
    if (day === lateDay) {
      measuredMonths++;
      if (h < early) below++;
    }
  }
  return { shareByDay: byDay.map((d) => d.sum / d.n), last63, day20BelowDay1: below / measuredMonths, conserved };
}

type Spread = { median: number; p10: number; p90: number };
type Medians = { engineMedian: number; referenceMedian: number };

type Slope = ReturnType<typeof olsSlope> & { pass: boolean };
type Welch = ReturnType<typeof welchT>;
type P8Point = { medianU: number; medianUnsat: number; selfOrganises: boolean };
type P8Sweep = { points: Record<string, P8Point>; pass: boolean };

type Fig7 = Record<"hp" | "diff", Record<"unweighted" | "weighted", { median: number; p5: number; p95: number }[]>>;
type Outcomes = { p1a: boolean; p1b: boolean; p1c: boolean; p2: boolean | null; p3: boolean | null };
type Medians1000 = { outcomes: Outcomes; n: number; meanU: number; maxU: number; p95Unsat: number; p2Negative: number; p3Negative: number };

type Band = { low: number; high: number; pass: boolean };
type SignCount = { count: number; n: number; interval: { lower: number; upper: number }; pass: boolean };

export interface Results {
  months: Record<string, number>; // each family's run length in months
  paper?: {
    p1: { meanU: Band; maxU: Band; p95Unsat: Band; pass: boolean } | null; // null unless there are exactly 100 runs
    p2: SignCount;
    p3: SignCount;
    p4: SignCount & { median: number };
    p5: SignCount & { median: number };
  };
  p6?: { price: Slope; output: Slope; pass: boolean };
  p7?: { n: number; positive: number; d: number[]; mean: number; t: number; df: number; p: number; pass: boolean };
  p8?: { a: { violations: Welch[]; decline: Welch; medianU: Record<string, number>; pass: boolean }; b: P8Sweep; c: P8Sweep };
  sensitivity?: Record<string, Medians1000 & { verdict: "same" | "differs" | null; cutMedians: { cutRate: number; cut5Rate: number; cut10Rate: number }; s3?: Record<string, { median: number; negative: number }>; main: Medians1000; p8k10?: { medianU: number; medianUnsat: number } }>;
  reported?: {
    dP: { p1: number; p99: number };
    fig7: { main: Fig7; reference?: Fig7 };
    cutMedians: { cutRate: number; cut5Rate: number; cut10Rate: number };
  };
  circulation?: unknown;
  ic2?: { meanU: ReturnType<typeof mannWhitney>; maxU: ReturnType<typeof mannWhitney>; p95Unsat: ReturnType<typeof mannWhitney>; pass: boolean };
  docking?: {
    statistics: Record<string, Medians & { mannWhitney: ReturnType<typeof mannWhitney>; A: ReturnType<typeof varghaDelaney>; hodgesLehmann: ReturnType<typeof hodgesLehmann>; consistent: boolean }>;
    docks: boolean;
    reportedOnly: Record<string, Medians | { referenceMedian: number } | { engine: Spread; reference: Spread }>;
  };
}

/** The reduced runs of one family directory (files sorted by run index), or undefined if the directory is absent. */
function readFamily<T>(dir: string, family: string): T[] | undefined {
  const path = join(dir, family);
  if (!existsSync(path)) return undefined;
  const index = (f: string) => Number.parseInt(f, 10);
  return readdirSync(path)
    .filter((f) => f.endsWith(".json"))
    .sort((a, b) => index(a) - index(b))
    .map((f) => JSON.parse(readFileSync(join(path, f), "utf8")) as T);
}

/** Nearest-rank median, as the protocol uses for run values. */
const nearestRankMedian = (x: readonly number[]) => percentile(x, 50);

const DOCKING_STATISTICS: [string, (s: RunStats) => number][] = [
  ["p1.meanU", (s) => s.p1.meanU],
  ["p1.maxU", (s) => s.p1.maxU],
  ["p1.p95Unsat", (s) => s.p1.p95Unsat],
  ["p2Rho", (s) => s.p2Rho],
  ["p3Rho", (s) => s.p3Rho],
  ["p4G1", (s) => s.p4G1],
  ["p5.medianShare", (s) => s.p5.medianShare],
];

const REPORTED_ONLY: [string, (s: RunStats) => number][] = [
  ["p5.g1Share", (s) => s.p5.g1Share],
  ["meanV", (s) => s.reported.meanV],
  ["idleShare", (s) => s.reported.idleShare],
  ["cutRate", (s) => s.reported.cutRate],
  ["meanPrice", (s) => s.reported.meanPrice],
  ["meanPriceWeighted", (s) => s.reported.meanPriceWeighted],
];

function docking(engine: RunStats[], reference: RunStats[]): NonNullable<Results["docking"]> {
  const statistics: NonNullable<Results["docking"]>["statistics"] = {};
  for (const [name, pick] of DOCKING_STATISTICS) {
    const x = engine.map(pick);
    const y = reference.map(pick);
    const test = mannWhitney(x, y, 0.01);
    const A = varghaDelaney(x, y);
    statistics[name] = {
      engineMedian: nearestRankMedian(x),
      referenceMedian: nearestRankMedian(y),
      mannWhitney: test,
      A,
      hodgesLehmann: hodgesLehmann(x, y),
      consistent: !test.reject && A.lower >= 0.29 && A.upper <= 0.71,
    };
  }
  const spread = (runs: RunStats[]): Spread => {
    const c = runs.map((s) => s.reported.cycleLength);
    return { median: nearestRankMedian(c), p10: percentile(c, 10), p90: percentile(c, 90) };
  };
  const reportedOnly: NonNullable<Results["docking"]>["reportedOnly"] = {};
  for (const [name, pick] of REPORTED_ONLY) reportedOnly[name] = { engineMedian: nearestRankMedian(engine.map(pick)), referenceMedian: nearestRankMedian(reference.map(pick)) };
  reportedOnly.fallbacks = { referenceMedian: nearestRankMedian(reference.map((s) => s.reported.fallbacks ?? 0)) };
  reportedOnly.cycleLength = { engine: spread(engine), reference: spread(reference) };
  return { statistics, docks: Object.values(statistics).every((s) => s.consistent), reportedOnly };
}

const P1_BANDS: [keyof RunStats["p1"], number, number][] = [["meanU", 4, 16], ["maxU", 30, 90], ["p95Unsat", -Infinity, 0.001]];

function paper(main: RunStats[]): NonNullable<Results["paper"]> {
  const sign = (values: number[], hit: (x: number) => boolean): SignCount => {
    const count = values.filter(hit).length;
    return { count, n: values.length, interval: clopperPearson(count, values.length), pass: count >= 95 };
  };
  let p1: NonNullable<Results["paper"]>["p1"] = null;
  if (main.length === 100) {
    const bands = P1_BANDS.map(([key, lo, hi]) => {
      const values = main.map((s) => s.p1[key]);
      const { low, high } = middleBand(values);
      return [key, { low, high, pass: low >= lo && high <= hi }] as const;
    });
    p1 = { ...Object.fromEntries(bands), pass: bands.every(([, b]) => b.pass) } as NonNullable<typeof p1>;
  }
  const p4G1 = main.map((s) => s.p4G1);
  const medianShare = main.map((s) => s.p5.medianShare);
  return {
    p1,
    p2: sign(main.map((s) => s.p2Rho), (x) => x < 0),
    p3: sign(main.map((s) => s.p3Rho), (x) => x < 0),
    p4: { ...sign(p4G1, (x) => x > 0), median: nearestRankMedian(p4G1) },
    p5: { ...sign(main.map((s) => s.p5.g1Share), (x) => x > 0), median: nearestRankMedian(medianShare) },
  };
}

/** IC-2 starts against the first 20 main runs, on the three P1 statistics. */
function ic2(runs: RunStats[], main: RunStats[]): NonNullable<Results["ic2"]> {
  const t = (pick: (s: RunStats) => number) => mannWhitney(runs.map(pick), main.slice(0, 20).map(pick), 0.01);
  const meanU = t((s) => s.p1.meanU);
  const maxU = t((s) => s.p1.maxU);
  const p95Unsat = t((s) => s.p1.p95Unsat);
  return { meanU, maxU, p95Unsat, pass: !(meanU.reject || maxU.reject || p95Unsat.reject) };
}

function p6(runs: { dP: number; dY: number; dm: number }[]): NonNullable<Results["p6"]> {
  const dm = runs.map((r) => r.dm);
  const slope = (y: number[], target: number, tolerance: number): Slope => {
    const fit = olsSlope(dm, y, 0.99);
    return { ...fit, pass: fit.lower <= target && target <= fit.upper && fit.lower >= target - tolerance && fit.upper <= target + tolerance };
  };
  const price = slope(runs.map((r) => r.dP), 1, 0.1);
  const output = slope(runs.map((r) => r.dY), 0, 0.1);
  return { price, output, pass: price.pass && output.pass };
}

/** P7: per history, the recession run's mean gap minus the boom run's; histories missing either file are skipped. */
function p7(dir: string): Results["p7"] {
  const path = join(dir, "p7c");
  if (!existsSync(path)) return undefined;
  const meanD = (h: number, kind: string) => {
    const file = join(path, `${h}-${kind}.json`);
    return existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as { meanD: number }).meanD : undefined;
  };
  const histories = [...new Set(readdirSync(path).map((f) => Number.parseInt(f, 10)))].sort((a, b) => a - b);
  const d: number[] = [];
  for (const h of histories) {
    const rec = meanD(h, "recession");
    const boom = meanD(h, "boom");
    if (rec !== undefined && boom !== undefined) d.push(rec - boom);
  }
  const t = pairedT(d);
  return { n: d.length, positive: d.filter((x) => x > 0).length, d, ...t, pass: t.p < 0.01 };
}

const P8A_CHAIN = ["kappa=0", "kappa=5", "base", "kappa=15", "kappa=20"]; // base is kappa = 10
const P8B = ["theta=100000", "theta=200000", "theta=300000", "theta=500000", "base", "theta=1000000"]; // base is theta = 0.75
const P8C = ["k=3", "k=4", "k=5", "k=6", "base", "k=10"]; // base is k = 7

function p8(runs: Record<string, { meanU: number; meanUnsat: number }>[]): NonNullable<Results["p8"]> {
  const u = (scenario: string) => runs.map((r) => r[scenario].meanU);
  const sweep = (scenarios: string[], failing: number): P8Sweep => {
    const points = Object.fromEntries(
      scenarios.map((s) => {
        const medianU = nearestRankMedian(u(s));
        const medianUnsat = nearestRankMedian(runs.map((r) => r[s].meanUnsat));
        return [s, { medianU, medianUnsat, selfOrganises: medianU <= 25 && medianUnsat <= 0.008 }];
      }),
    );
    // The first `failing` points must not self-organise, the rest must.
    return { points, pass: scenarios.every((s, i) => points[s].selfOrganises === i >= failing) };
  };
  const violations = P8A_CHAIN.slice(0, -1).map((s, i) => welchT(u(P8A_CHAIN[i + 1]), u(s)));
  const decline = welchT(u("kappa=0"), u("kappa=20"));
  return {
    a: { violations, decline, medianU: { "kappa=30": nearestRankMedian(u("kappa=30")), "kappa=50": nearestRankMedian(u("kappa=50")) }, pass: violations.every((v) => v.p >= 0.01) && decline.p < 0.01 },
    b: sweep(P8B, 2),
    c: sweep(P8C, 2),
  };
}

/** Medians and sign counts of the P1 statistics and P2/P3 correlations, from runs' (first) 1000 measured months. */
function sensitivityPoint(runs: { meanU: number; maxU: number; p95Unsat: number; p2Rho: number; p3Rho: number }[]): Medians1000 {
  const meanU = nearestRankMedian(runs.map((r) => r.meanU));
  const maxU = nearestRankMedian(runs.map((r) => r.maxU));
  const p95Unsat = nearestRankMedian(runs.map((r) => r.p95Unsat));
  const p2Negative = runs.filter((r) => r.p2Rho < 0).length;
  const p3Negative = runs.filter((r) => r.p3Rho < 0).length;
  // Amendment 2026-12-29, third: P1 by the median in the paper's band; P2 and P3 by rho < 0 in 19 of 20 runs (defined for 20 runs only).
  const medians = { meanU, maxU, p95Unsat };
  const [a, b, cBand] = P1_BANDS.map(([key, lo, hi]) => medians[key] >= lo && medians[key] <= hi);
  const sign = (negative: number) => (runs.length === 20 ? negative >= 19 : null);
  return { outcomes: { p1a: a, p1b: b, p1c: cBand, p2: sign(p2Negative), p3: sign(p3Negative) }, n: runs.length, meanU, maxU, p95Unsat, p2Negative, p3Negative };
}

function fig7(runs: RunStats[]): Fig7 {
  const band = (pick: (s: RunStats) => number[]) =>
    Array.from({ length: 17 }, (_, l) => {
      const v = runs.map((s) => pick(s)[l]);
      return { median: nearestRankMedian(v), p5: percentile(v, 5), p95: percentile(v, 95) };
    });
  return {
    hp: { unweighted: band((s) => s.reported.fig7.hp.unweighted), weighted: band((s) => s.reported.fig7.hp.weighted) },
    diff: { unweighted: band((s) => s.reported.fig7.diff.unweighted), weighted: band((s) => s.reported.fig7.diff.weighted) },
  };
}

function reported(main: RunStats[], reference: RunStats[] | undefined): NonNullable<Results["reported"]> {
  const dP = main.flatMap((s) => s.dP);
  const cut = (pick: (s: RunStats) => number) => nearestRankMedian(main.map(pick));
  return {
    dP: { p1: percentile(dP, 1), p99: percentile(dP, 99) },
    fig7: { main: fig7(main), ...(reference && { reference: fig7(reference) }) },
    cutMedians: { cutRate: cut((s) => s.reported.cutRate), cut5Rate: cut((s) => s.reported.cut5Rate), cut10Rate: cut((s) => s.reported.cut10Rate) },
  };
}

/** The comparison's results over a directory of reduced runs; a family missing from the directory leaves its section out. */
export async function report(dir: string): Promise<Results> {
  const results: Results = { months: {} };
  const stats = (family: string) => {
    const runs = readFamily<RunStats>(dir, family);
    const lengths = new Set(runs?.map((r) => r.months));
    if (lengths.size > 1) throw new Error(`the runs of ${family} disagree on months: ${[...lengths].join(", ")}`);
    if (runs?.length) results.months[family] = runs[0].months;
    if ((family === "main" || family === "reference") && runs?.some((r) => r.p4G1 === null)) throw new Error(`a run of ${family} has p4G1 null: it recorded no firm sizes`);
    return runs;
  };
  const main = stats("main");
  const reference = stats("reference");
  if (main && reference) results.docking = docking(main, reference);
  if (main) results.paper = paper(main);
  const ic2Runs = stats("ic2");
  const p6Runs = readFamily<{ dP: number; dY: number; dm: number }>(dir, "p6");
  if (p6Runs) results.p6 = p6(p6Runs);
  const p7Result = p7(dir);
  if (p7Result) results.p7 = p7Result;
  const p8Runs = readFamily<Record<string, { meanU: number; meanUnsat: number }>>(dir, "p8");
  if (p8Runs) results.p8 = p8(p8Runs);
  if (main) results.reported = reported(main, reference);
  const sens = readdirSync(dir).filter((f) => f.startsWith("sens-S")).sort();
  if (main && sens.length) {
    const first = sensitivityPoint(main.slice(0, 20).map((s) => ({ ...s.first1000 })));
    results.sensitivity = {};
    for (const name of sens) {
      const runs = stats(name)!;
      const point = sensitivityPoint(runs.map((s) => ({ ...s.p1, p2Rho: s.p2Rho, p3Rho: s.p3Rho })));
      const k10 = name === "sens-S9" ? p8Runs?.map((r) => r["k=10"]) : undefined;
      const cuts = (pick: (s: RunStats) => number) => nearestRankMedian(runs.map(pick));
      const cutMedians = { cutRate: cuts((s) => s.reported.cutRate), cut5Rate: cuts((s) => s.reported.cut5Rate), cut10Rate: cuts((s) => s.reported.cut10Rate) };
      const s3 = runs.every((s) => s.s3)
        ? Object.fromEntries((["p2Weighted", "p2Delta3", "p2Delta12", "p3End"] as const).map((key) => {
            const v = runs.map((s) => s.s3![key]);
            return [key, { median: nearestRankMedian(v), negative: v.filter((x) => x < 0).length }];
          }))
        : undefined;
      const keys = Object.keys(point.outcomes) as (keyof Outcomes)[];
      const verdict = keys.some((k) => point.outcomes[k] === null || first.outcomes[k] === null) ? null : keys.every((k) => point.outcomes[k] === first.outcomes[k]) ? "same" : "differs";
      results.sensitivity[name] = { ...point, verdict, cutMedians, ...(s3 && { s3 }), main: first, ...(k10 && { p8k10: { medianU: nearestRankMedian(k10.map((r) => r.meanU)), medianUnsat: nearestRankMedian(k10.map((r) => r.meanUnsat)) } }) };
    }
  }
  const circPath = join(dir, "circ.json");
  if (existsSync(circPath)) results.circulation = JSON.parse(readFileSync(circPath, "utf8"));
  if (main && ic2Runs) results.ic2 = ic2(ic2Runs, main);
  return results;
}

export const DEFAULT_RESULTS = fileURLToPath(new URL("../../../docs/docking/lengnick-2013/results.json", import.meta.url));

const USAGE = `usage:
  node compare.ts reduce <main|ic2|sens|p6|p7h|p7c|p8|circ> <runner output, .gz allowed> [--burn-in N]
  node compare.ts reference <seed> [--burn-in N] [--months M]
  node compare.ts --report <dir> [--out <file>]`;

async function reduceFile(kind: string, file: string, burnIn: number | undefined): Promise<unknown> {
  const raw = createReadStream(file);
  const rows = readRows(file.endsWith(".gz") ? raw.pipe(createGunzip()) : raw);
  const opt = burnIn === undefined ? {} : { burnIn };
  switch (kind) {
    case "main":
    case "ic2":
    case "sens":
      return reduceMonths(engineMonths(rows), { burnIn: burnIn ?? 1000 });
    case "p6": return reduceP6(rows);
    case "p7h": return reduceP7h(rows, opt);
    case "p7c": return reduceP7c(rows);
    case "p8": return reduceP8(rows, opt);
    case "circ": return reduceCirc(rows, burnIn === undefined ? {} : { burnInMonths: burnIn });
    default: throw new UsageError();
  }
}

class UsageError extends Error {
  constructor() {
    super(USAGE);
  }
}

async function main(args: string[]): Promise<void> {
  const flag = (name: string) => {
    const i = args.indexOf(name);
    return i < 0 ? undefined : args[i + 1];
  };
  const number = (name: string) => (flag(name) === undefined ? undefined : Number(flag(name)));
  const [command, a, b] = args;
  if (command === "reduce" && a && b) {
    console.log(JSON.stringify(await reduceFile(a, b, number("--burn-in"))));
  } else if (command === "reference" && a) {
    const burnIn = number("--burn-in") ?? 1000;
    const months = number("--months") ?? 6000;
    const records = simulate({ start: "ic1", seed: Number(a), burnIn: burnIn - 1, months: months + 1 });
    console.log(JSON.stringify(await reduceMonths(referenceMonths(records), { burnIn: 1 })));
  } else if (command === "--report" && a) {
    const out = flag("--out") ?? DEFAULT_RESULTS;
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, JSON.stringify(await report(a), null, 2) + "\n");
    console.log(out);
  } else throw new UsageError();
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch((e: Error) => {
    console.error(e.message);
    process.exit(1);
  });
}
