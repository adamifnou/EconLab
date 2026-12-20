// The pre-registered gates of protocol 9 over period records.

import { dispersion, efficiency, rmsdLastThird, type Period, type Schedules } from "./metrics.ts";
import { ksTwoSample, tost, wilcoxonGreater } from "./stats.ts";

type Gate = { p: number; pass: boolean };

const mean = (v: number[]): number => v.reduce((a, b) => a + b, 0) / v.length;
const percent = (period: Period, schedules: Schedules): number => {
  const { realised, max } = efficiency(period, schedules);
  return (100 * realised) / max;
};

/** S2: ZI-C beats ZI-U on efficiency (a), price RMSD (b) and profit dispersion (c), over the first 1,000 periods. */
export function s2(
  ziC: Period[],
  ziU: Period[],
  schedules: Schedules,
  equilibrium: number,
): { a: Gate; b: Gate; c: Gate; pass: boolean } {
  const c = ziC.slice(0, 1000);
  const u = ziU.slice(0, 1000);
  const gate = (better: number[], worse: number[]): Gate => {
    const { p } = wilcoxonGreater(better, worse);
    return { p, pass: p < 0.002 }; // alpha 0.01 over the five markets
  };
  const a = gate(c.map((x) => percent(x, schedules)), u.map((x) => percent(x, schedules)));
  // Pairs where either period has no trades are dropped.
  const pairs = c
    .map((x, i) => [rmsdLastThird(x, equilibrium), rmsdLastThird(u[i], equilibrium)])
    .filter((pair): pair is [number, number] => pair[0] !== null && pair[1] !== null);
  const b = gate(pairs.map((pair) => pair[1]), pairs.map((pair) => pair[0]));
  const dispersions = (periods: Period[]) => periods.map((x) => dispersion(x, schedules, equilibrium));
  const dc = gate(dispersions(u), dispersions(c));
  return { a, b, c: dc, pass: a.pass && b.pass && dc.pass };
}

/** S4: TOST on mean efficiency (margin 0.5 pp, alpha 0.05) over the first 2,000 periods, with a KS diagnostic. */
export function s4(engine: Period[], reference: Period[], schedules: Schedules) {
  const e = engine.slice(0, 2000).map((x) => percent(x, schedules));
  const r = reference.slice(0, 2000).map((x) => percent(x, schedules));
  const { diff, p } = tost(e, r, 0.5);
  return { engineMean: mean(e), referenceMean: mean(r), diff, p, pass: p < 0.05, ks: ksTwoSample(e, r) };
}

/** The mean efficiency, rounded to 0.1 pp, against the published value. */
export function transcription(periods: Period[], schedules: Schedules, published: number) {
  const meanPct = Math.round(10 * mean(periods.map((x) => percent(x, schedules)))) / 10;
  return { meanPct, pass: Math.abs(meanPct - published) < 1e-9 };
}

export function sameSchedules(a: Schedules, b: Schedules): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
