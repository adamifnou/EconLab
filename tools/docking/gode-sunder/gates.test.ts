import { describe, expect, it } from "vitest";
import { s2, s4, sameSchedules, transcription } from "./gates.ts";

// Synthetic periods on a tiny market, worked by hand. Buyers [[10, 6], [8]], sellers [[3, 5], [4]]: max surplus 12.
// With equilibrium price p = 6 the theoretical profits are buyers 4 and 2, sellers 4 and 2 (strictly above/below p).
const SCHEDULES = { buyers: [[10, 6], [8]], sellers: [[3, 5], [4]] };
const P = 6;

type Trade = { buyer: number; seller: number; price: number; value: number; cost: number };
const trade = (price: number, value: number, cost: number, buyer = 0, seller = 0): Trade => ({
  buyer, seller, price, value, cost,
});
const period = (...trades: Trade[]) => ({ trades, capped: false });
const times = <T>(n: number, make: (i: number) => T) => Array.from({ length: n }, (_, i) => make(i));

// Efficient period: surplus 7 + 4 = 11 of 12, both trades at 6. Profits 4, 2 | 3, 2: dispersion sqrt(1/4), RMSD 0.
const good = () => period(trade(6, 10, 3, 0, 0), trade(6, 8, 4, 1, 1));
// Poor period: one trade of surplus 5 of 12 at price 9; buyer 1 loses 1. RMSD 3, dispersion sqrt(33/4).
const poor = () => period(trade(9, 8, 3, 1, 0));

describe("s2", () => {
  it("passes a, b and c when ZI-C is clearly better on every measure in every period", () => {
    const r = s2(times(20, good), times(20, poor), SCHEDULES, P);
    for (const gate of [r.a, r.b, r.c]) {
      expect(gate.pass).toBe(true);
      expect(gate.p).toBeLessThan(0.002);
    }
    expect(r.pass).toBe(true);
  });

  it("fails everything on identical inputs (every difference is zero, p = 1)", () => {
    const r = s2(times(20, good), times(20, good), SCHEDULES, P);
    expect(r.a).toEqual({ p: 1, pass: false });
    expect(r.b.pass).toBe(false);
    expect(r.c.pass).toBe(false);
    expect(r.pass).toBe(false);
  });

  it("fails overall when one criterion fails: ZI-C more efficient but its prices are farther from p", () => {
    // ZI-C trades at 9 (RMSD 3); ZI-U trades at 6 (RMSD 0), and is less efficient (surplus 5).
    const far = () => period(trade(9, 10, 3, 0, 0), trade(9, 8, 4, 1, 1));
    const near = () => period(trade(6, 8, 3, 1, 0));
    const r = s2(times(20, far), times(20, near), SCHEDULES, P);
    expect(r.a.pass).toBe(true);
    expect(r.b.pass).toBe(false);
    expect(r.pass).toBe(false);
  });

  it("drops pairs where either period has no trades from the RMSD comparison", () => {
    // Ten pairs have an empty ZI-U period; the other ten still decide b.
    const ziu = times(20, (i) => (i < 10 ? period() : poor()));
    const r = s2(times(20, good), ziu, SCHEDULES, P);
    expect(r.b.pass).toBe(true);
  });

  it("uses only the first 1,000 periods", () => {
    // After period 1,000 the roles flip; if they counted, ZI-C would not win.
    const zic = times(1010, (i) => (i < 1000 ? good() : poor()));
    const ziu = times(1010, (i) => (i < 1000 ? poor() : good()));
    expect(s2(zic, ziu, SCHEDULES, P).pass).toBe(true);
  });
});

// Efficiency 11/12, 10/12 and 9/12 (91.667, 83.333 and 75 pp) from surpluses 7 + 4, 7 + 3 and 7 + 2.
const eff11 = () => period(trade(6, 10, 3), trade(6, 8, 4, 1, 1));
const eff10 = () => period(trade(6, 10, 3), trade(6, 8, 5, 1, 1));
const eff9 = () => period(trade(6, 10, 3), trade(6, 8, 6, 1, 1));
const alternating = (n: number, other: () => ReturnType<typeof period>) =>
  times(n, (i) => (i % 2 === 0 ? eff11() : other()));

describe("s4", () => {
  it("accepts equal distributions: diff 0, TOST p tiny, KS d = 0", () => {
    // 2,000 periods alternating 91.667 and 83.333: mean 87.5, variance about 17.4, se about 0.13 against margin 0.5.
    const r = s4(alternating(2000, eff10), alternating(2000, eff10), SCHEDULES);
    expect(r.engineMean).toBeCloseTo(87.5, 6);
    expect(r.referenceMean).toBeCloseTo(87.5, 6);
    expect(r.diff).toBeCloseTo(0, 9);
    expect(r.p).toBeLessThan(0.001);
    expect(r.pass).toBe(true);
    expect(r.ks.d).toBe(0);
  });

  it("rejects equivalence when the means differ by more than the margin", () => {
    // Engine alternates 91.667 and 75 (mean 83.333); reference 91.667 and 83.333 (mean 87.5): diff -4.1667.
    const r = s4(alternating(2000, eff9), alternating(2000, eff10), SCHEDULES);
    expect(r.engineMean).toBeCloseTo(83.3333333, 5);
    expect(r.referenceMean).toBeCloseTo(87.5, 6);
    expect(r.diff).toBeCloseTo(-4.1666667, 5);
    expect(r.p).toBeGreaterThan(0.5);
    expect(r.pass).toBe(false);
    expect(r.ks.d).toBeGreaterThan(0);
  });

  it("uses only the first 2,000 periods of each", () => {
    const engine = [...alternating(2000, eff10), ...times(100, eff9)];
    const r = s4(engine, alternating(2000, eff10), SCHEDULES);
    expect(r.diff).toBeCloseTo(0, 9);
    expect(r.pass).toBe(true);
  });
});

describe("transcription", () => {
  it("compares the mean efficiency, rounded to 0.1 pp, with the published value", () => {
    // Every period realises 7 of 12 = 58.333 pp.
    const ziu = times(10, () => period(trade(6, 10, 3)));
    const ok = transcription(ziu, SCHEDULES, 58.3);
    expect(ok.meanPct).toBeCloseTo(58.3, 9);
    expect(ok.pass).toBe(true);
    expect(transcription(ziu, SCHEDULES, 58.4).pass).toBe(false);
  });

  it("rounds 91.667 up to 91.7", () => {
    const r = transcription(times(5, good), SCHEDULES, 91.7);
    expect(r.meanPct).toBeCloseTo(91.7, 9);
    expect(r.pass).toBe(true);
  });
});

describe("sameSchedules", () => {
  it("is true for deep-equal schedules and false for any difference", () => {
    const copy = JSON.parse(JSON.stringify(SCHEDULES));
    expect(sameSchedules(SCHEDULES, copy)).toBe(true);
    expect(sameSchedules(SCHEDULES, { ...copy, buyers: [[10, 6], [9]] })).toBe(false);
    expect(sameSchedules(SCHEDULES, { ...copy, sellers: [[3, 5]] })).toBe(false);
    expect(sameSchedules(SCHEDULES, { ...copy, sellers: [[3, 5], [4], []] })).toBe(false);
  });
});
