import { describe, expect, it } from "vitest";
import { fingerprint, variantSummary, verdict } from "./compare.ts";

const event = (amount: number) => ({
  scenario: "zi_c", seed: 1, tick: 1, kind: "trade", related: [0, 1],
  changes: [[0, "money", -amount], [1, "money", amount]],
});
const output = (amount: number, environment = "native a") => ({
  metadata: { environment, engine: "0.1.0" },
  rows: [],
  events: [event(amount), event(amount + 1)],
});

describe("fingerprint", () => {
  it("is a deterministic SHA-256 hex digest", () => {
    const a = fingerprint([output(7), output(9)]);
    expect(a).toMatch(/^[0-9a-f]{64}$/);
    expect(fingerprint([output(7), output(9)])).toBe(a);
  });

  it("changes when one change amount changes", () => {
    expect(fingerprint([output(7), output(10)])).not.toBe(fingerprint([output(7), output(9)]));
  });

  it("ignores everything but the events arrays", () => {
    const other = { ...output(7, "wasm b"), rows: [{ x: 1 }], note: "different" };
    other.metadata.engine = "9.9.9";
    expect(fingerprint([other, output(9)])).toBe(fingerprint([output(7), output(9)]));
  });

  it("depends on the order of the outputs", () => {
    expect(fingerprint([output(9), output(7)])).not.toBe(fingerprint([output(7), output(9)]));
  });
});

const market = (n: number, s2 = true, s4 = true, transcription = true) => ({
  market: n, s2: { pass: s2 }, s4: { pass: s4 }, transcription: { pass: transcription },
});

describe("verdict", () => {
  it("passes when every gate passes and the fingerprint matches", () => {
    const r = verdict([1, 2, 3, 4, 5].map((n) => market(n)), { fingerprint: "abc", expected: "abc" });
    expect(r).toEqual({ pass: true, failures: [] });
  });

  it("names each failed gate with its market", () => {
    const results = [market(1), market(2, true, false), market(3, false), market(4, true, true, false), market(5)];
    const r = verdict(results, { fingerprint: "abc", expected: "abc" });
    expect(r.pass).toBe(false);
    expect([...r.failures].sort()).toEqual(["market 2 S4", "market 3 S2", "market 4 transcription"]);
  });

  it("names the fingerprint when it differs", () => {
    const r = verdict([market(1)], { fingerprint: "abc", expected: "abd" });
    expect(r).toEqual({ pass: false, failures: ["fingerprint"] });
  });

  it("reports gate and fingerprint failures together", () => {
    const r = verdict([market(2, false)], { fingerprint: "x", expected: "y" });
    expect([...r.failures].sort()).toEqual(["fingerprint", "market 2 S2"]);
    expect(r.pass).toBe(false);
  });
});

describe("variantSummary", () => {
  // Market: buyers [[10, 6], [8]], sellers [[3, 5], [4]] (max surplus 12).
  const schedules = { buyers: [[10, 6], [8]], sellers: [[3, 5], [4]] };
  const t = (price: number, value: number, cost: number, buyer: number, seller: number) => ({ buyer, seller, price, value, cost });
  // Period 1: surplus 7 + 4 + 0 = 11 of 12 (91.667 pp), three trades, the last a zero-surplus one at 5.
  // Period 2: one trade, surplus 5 of 12 (41.667 pp), at price 9; buyer 1 earns -1, seller 0 earns 6.
  const periods = [
    { trades: [t(6, 10, 3, 0, 0), t(6, 8, 4, 1, 1), t(5, 5, 5, 0, 1)], capped: false },
    { trades: [t(9, 8, 3, 1, 0)], capped: false },
  ];

  it("reports efficiency, S3, trades per period, and the price-dependent RMSD and dispersion at p", () => {
    // p = 6. Mean efficiency (91.667 + 41.667) / 2 = 66.667; 2 trades per period on average.
    // Last-third RMSD: period 1 last trade 5 (deviation 1) -> 1, period 2 price 9 -> 3: mean 2.
    // Without zero-surplus trades: period 1 last trade is 6 -> 0, period 2 -> 3: mean 1.5.
    // Dispersion (theoretical profits 4, 2 | 4, 2): period 1 gaps 0, 0, 1, 0 -> sqrt(1/4) = 0.5;
    // period 2 gaps -4, -3, 2, -2 -> sqrt(33/4) = 2.87228; mean 1.68614.
    // S3: the mean of 6 periods drawn from {41.667, 91.667} spans the whole range at 99.9%
    // (all six equal has probability 1/64, far above the 0.05% tail), so low 41.667 and high 91.667.
    const r = variantSummary(periods, schedules, 6, 66, 1);
    expect(r.mean_efficiency).toBeCloseTo(66.6667, 3);
    expect(r.trades_per_period).toBeCloseTo(2, 9);
    expect(r.rmsd_last_third).toBeCloseTo(2, 4);
    expect(r.rmsd_last_third_without_zero_surplus).toBeCloseTo(1.5, 4);
    expect(r.dispersion).toBeCloseTo(1.68614, 4);
    expect(r.s3.published).toBe(66);
    expect(r.s3.low).toBeCloseTo(41.6667, 3);
    expect(r.s3.high).toBeCloseTo(91.6667, 3);
    expect(r.s3.inside).toBe(true);
  });

  it("changing p changes rmsd and dispersion but not the efficiency or trade count", () => {
    // p = 4: RMSD period 1 |5 - 4| = 1, period 2 |9 - 4| = 5 -> 3; without zero-surplus |6 - 4| = 2 and 5 -> 3.5.
    // Theoretical profits 8, 4 | 1, 0: period 1 gaps -4, -2, 2, 2 -> sqrt(28/4) = 2.64575;
    // period 2 gaps -8, -5, 5, 0 -> sqrt(114/4) = 5.33854; mean 3.99215.
    const six = variantSummary(periods, schedules, 6, 66, 1);
    const four = variantSummary(periods, schedules, 4, 66, 1);
    expect(four.rmsd_last_third).toBeCloseTo(3, 4);
    expect(four.rmsd_last_third_without_zero_surplus).toBeCloseTo(3.5, 4);
    expect(four.dispersion).toBeCloseTo(3.99215, 4);
    expect(four.mean_efficiency).toBe(six.mean_efficiency);
    expect(four.trades_per_period).toBe(six.trades_per_period);
    expect(four.s3).toEqual(six.s3);
  });

  it("averages the RMSD only over periods that have trades", () => {
    const withEmpty = [...periods, { trades: [], capped: false }];
    expect(variantSummary(withEmpty, schedules, 6, 66, 1).rmsd_last_third).toBeCloseTo(2, 4);
  });
});
