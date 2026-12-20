// Docks the engine against the Gode and Sunder (1993) protocol and the clean-room reference.
// Run: node tools/docking/gode-sunder/compare.ts [--report] [--update-fingerprint]

import { createHash } from "node:crypto";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dispersion, efficiency, periodsOf, rmsdBySequence, rmsdLastThird, schedulesOf, type Period } from "./metrics.ts";
import { ols, predictiveInterval } from "./stats.ts";
import { s2, s4, sameSchedules, transcription } from "./gates.ts";
import { SCHEDULES, simulate } from "./reference.ts";

/** SHA-256 over each output's `events` array, in order. */
export function fingerprint(outputs: { events: unknown[] }[]): string {
  const hash = createHash("sha256");
  for (const output of outputs) hash.update(JSON.stringify(output.events) + "\n");
  return hash.digest("hex");
}

type MarketResult = { market: number; s2: { pass: boolean }; s4: { pass: boolean }; transcription: { pass: boolean } };

export function verdict(
  results: MarketResult[],
  print: { fingerprint: string; expected: string },
): { pass: boolean; failures: string[] } {
  const failures = results.flatMap((r) =>
    (
      [
        ["S2", r.s2],
        ["S4", r.s4],
        ["transcription", r.transcription],
      ] as const
    )
      .filter(([, gate]) => !gate.pass)
      .map(([name]) => `market ${r.market} ${name}`),
  );
  if (print.fingerprint !== print.expected) failures.push("fingerprint");
  return { pass: failures.length === 0, failures };
}

const ROOT = new URL("../../../", import.meta.url).pathname;
const DOCS = `${ROOT}docs/docking/gode-sunder-1993/`;
const FINGERPRINT = `${ROOT}tools/docking/gode-sunder/fingerprint.txt`;
const EQUILIBRIUM = [82, 69, 95, 170, 128];
const TABLE_1 = [-0.64, -0.61, -1.23, -3.59, -0.83];
const TABLE_2_ZI_U = [90.0, 90.0, 76.7, 48.8, 86.0];
const TABLE_2_ZI_C = [99.9, 99.2, 99.0, 98.2, 97.1];
const TABLE_3_ZI_U = [225.48, 253.12, 90.54, 363.8, 156.28];
const TABLE_3_ZI_C = [28.53, 49.81, 15.9, 60.47, 19.07];
const CAPS = [100, 300, 1000, 3000];

type Output = { metadata: unknown; events: Record<string, unknown>[] };
type Manifest = Parameters<typeof schedulesOf>[0];

const run = (file: string): Output => {
  const r = spawnSync(`${ROOT}target/release/econlab-experiment`, [DOCS + file], { maxBuffer: 2 ** 31 - 1 });
  if (r.status !== 0) throw new Error(`${file} failed: ${r.stderr}`);
  return JSON.parse(r.stdout.toString());
};
const manifestOf = (file: string): Manifest => JSON.parse(readFileSync(DOCS + file, "utf8"));

const mean = (v: number[]): number => v.reduce((a, b) => a + b, 0) / v.length;
const round = (x: number): number => Number(x.toPrecision(6));
const percents = (periods: Period[], sched: ReturnType<typeof schedulesOf>): number[] =>
  periods.map((p) => (100 * efficiency(p, sched).realised) / efficiency(p, sched).max);
const meanOf = (v: (number | null)[]): number => mean(v.filter((x): x is number => x !== null));
const slope = (periods: Period[], eq: number) => {
  const rows = rmsdBySequence(periods, eq);
  const fit = ols(rows.map((r) => r.seq), rows.map((r) => r.rmsd));
  return { slope: round(fit.slope), se: round(fit.se), r2: round(fit.r2) };
};
const interval = (effs: number[], published: number, seed: number) => {
  const [low, high] = predictiveInterval(effs, 6, 10000, 0.999, seed);
  return { low: round(low), high: round(high), published, inside: published >= low && published <= high };
};

function main(): void {
  const args = process.argv.slice(2);
  const report = args.includes("--report");
  const started = Date.now();
  const build = spawnSync("cargo", ["build", "--release", "-q", "-p", "econlab-experiment"], { cwd: ROOT, stdio: "inherit" });
  if (build.status !== 0) process.exit(1);

  const failures: string[] = [];
  const outputs: Output[] = [];
  const results: (MarketResult & Record<string, any>)[] = [];
  const cells: Record<string, any>[] = [];
  console.log("market  S2 p(a b c)                S4 engine ref  diff   p      KS d   ZI-U%  pass");
  for (let n = 1; n <= 5; n++) {
    const out = run(`market-${n}.experiment.json`);
    outputs.push(out);
    const manifest = manifestOf(`market-${n}.json`);
    const sched = schedulesOf(manifest);
    if (!sameSchedules(sched, SCHEDULES[n])) failures.push(`market ${n} schedules`);
    const zic = periodsOf(out as never, manifest, "zi_c", 2000);
    const ziu = periodsOf(out as never, manifest, "zi_u", 2000);
    const ref = simulate({ market: n, rule: "zi_c", periods: 2000, seed: n });
    const eq = EQUILIBRIUM[n - 1];
    const r2 = s2(zic, ziu, sched, eq);
    const r4 = s4(zic, ref, sched);
    const tr = transcription(ziu, sched, TABLE_2_ZI_U[n - 1]);
    results.push({ market: n, s2: r2, s4: r4, transcription: tr });
    cells.push({ n, out, manifest, sched, zic, ziu, eq });
    const f = (x: number, d = 3) => x.toFixed(d);
    console.log(
      `${n}       ${[r2.a, r2.b, r2.c].map((g) => g.p.toExponential(1)).join(" ")}   ${f(r4.engineMean, 2)} ${f(r4.referenceMean, 2)} ${f(r4.diff)} ${r4.p.toExponential(1)} ${f(r4.ks.d, 4)} ${f(tr.meanPct, 1)} ${r2.pass && r4.pass && tr.pass ? "pass" : "FAIL"}`,
    );
  }
  const actual = fingerprint(outputs);
  if (args.includes("--update-fingerprint")) writeFileSync(FINGERPRINT, actual + "\n");
  const expected = existsSync(FINGERPRINT) ? readFileSync(FINGERPRINT, "utf8").trim() : "";
  const result = verdict(results, { fingerprint: actual, expected });
  failures.push(...result.failures);
  console.log(`fingerprint ${actual.slice(0, 16)}`);
  console.log(failures.length === 0 ? "PASS" : `FAIL: ${failures.join(", ")}`);
  if (report) writeReport(cells, results);
  console.log(`${((Date.now() - started) / 1000).toFixed(1)} s`);
  if (failures.length > 0) process.exit(1);
}

function writeReport(cells: Record<string, any>[], results: Record<string, any>[]): void {
  const markets = cells.map((c, i) => {
    const { n, sched, zic, ziu, eq } = c;
    const rmsd = (periods: Period[], dropZeroSurplus: boolean) =>
      round(meanOf(periods.map((p) => rmsdLastThird(p, eq, { dropZeroSurplus }))));
    const disp = (periods: Period[]) => round(mean(periods.map((p) => dispersion(p, sched, eq))));
    const effC = percents(zic, sched);
    // Sensitivity: 1,000 periods per scenario.
    const sens = run(`market-${n}.sensitivity.json`);
    const manifest = c.manifest;
    const at = (name: string) => periodsOf(sens as never, manifest, name, 1000);
    const cap = (name: string, withSlope: boolean) => {
      const periods = at(name);
      return {
        mean_efficiency: round(mean(percents(periods, sched))),
        ...(withSlope ? { rmsd_slope: slope(periods, eq).slope } : {}),
        periods_capped: periods.filter((p) => p.capped).length,
      };
    };
    return {
      market: n,
      zi_c_mean_efficiency: round(mean(effC)),
      zi_u_mean_efficiency: round(mean(percents(ziu, sched))),
      s2: results[i].s2,
      s3: interval(effC, TABLE_2_ZI_C[n - 1], n),
      s4: results[i].s4,
      transcription: results[i].transcription,
      mean_last_third_rmsd: {
        zi_c: rmsd(zic, false), zi_c_without_zero_surplus: rmsd(zic, true),
        zi_u: rmsd(ziu, false), zi_u_without_zero_surplus: rmsd(ziu, true),
      },
      table_1_slope: { ...slope(zic, eq), published: TABLE_1[n - 1] },
      mean_dispersion: {
        zi_c: disp(zic), zi_c_published: TABLE_3_ZI_C[n - 1], zi_u: disp(ziu), zi_u_published: TABLE_3_ZI_U[n - 1],
      },
      mean_trades_per_period: { zi_c: round(mean(zic.map((p) => p.trades.length))), zi_u: round(mean(ziu.map((p) => p.trades.length))) },
      r2_zi_c_ignore_mean_efficiency: round(mean(percents(at("zi_c_ignore"), sched))),
      r3_caps: Object.fromEntries(
        CAPS.map((k) => [k, { zi_c: cap(`zi_c_cap${k}`, true), zi_u: cap(`zi_u_cap${k}`, false) }]),
      ),
    };
  });
  const variant = (name: string, published: number, seed: number) => {
    const manifest = manifestOf(`${name}.json`);
    const sched = schedulesOf(manifest);
    const periods = periodsOf(run(`${name}.experiment.json`) as never, manifest, "zi_c", 1000);
    const effs = percents(periods, sched);
    return { mean_efficiency: round(mean(effs)), s3: interval(effs, published, seed) };
  };
  const first = cells[0].out as Output;
  const results_json = {
    notes: "Table 1 slope: ols of the by-sequence RMSD on sequence number over all 2,000 ZI-C periods. Sensitivity and variants use 1,000 periods, seed 1. S3: 99.9% predictive interval of a mean of 6 periods, 10,000 resamples.",
    metadata: first.metadata,
    commit: execFileSync("git", ["rev-parse", "HEAD"], { cwd: ROOT }).toString().trim(),
    markets,
    variants: {
      r1_market_1_step_split: variant("market-1-step-split", 99.9, 1),
      r1_market_5_split_2_4: variant("market-5-split-2-4", 97.1, 5),
      r1_market_5_split_4_2: variant("market-5-split-4-2", 97.1, 5),
      r4_market_1_d2_equilibrium_83: variant("market-1-d2", 99.9, 1),
    },
  };
  writeFileSync(`${DOCS}results.json`, JSON.stringify(results_json, null, 2) + "\n");
}

if (import.meta.main) main();
