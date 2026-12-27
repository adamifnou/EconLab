// Tests for the clean-room Lengnick (2013) reference, written from
// docs/docking/lengnick-2013.md alone. Money is in nanos, goods in milli-goods.
import { describe, expect, it } from "vitest";
import { initialWorld, makeRng, totalMoney } from "./reference.ts";

const UNIT = 1_000_000_000; // one money unit in nanos

describe("generator", () => {
  const take = (r: ReturnType<typeof makeRng>, n: number) => Array.from({ length: n }, () => r.next());

  it("repeats for the same seed and differs for another", () => {
    expect(take(makeRng(7), 20)).toEqual(take(makeRng(7), 20));
    expect(take(makeRng(7), 20)).not.toEqual(take(makeRng(8), 20));
  });

  it("gives distinct streams under one seed", () => {
    expect(take(makeRng(7, "init"), 20)).not.toEqual(take(makeRng(7, "days"), 20));
    expect(take(makeRng(7, "init"), 20)).toEqual(take(makeRng(7, "init"), 20));
  });

  it("draws below(n) in range and reaches every value", () => {
    const r = makeRng(1);
    const seen = new Set<number>();
    for (let i = 0; i < 2000; i++) {
      const v = r.below(6);
      expect(Number.isInteger(v) && v >= 0 && v < 6).toBe(true);
      seen.add(v);
    }
    expect(seen.size).toBe(6);
  });

  it("draws below(n) for n beyond 32 bits", () => {
    const r = makeRng(2);
    const big = 100 * UNIT;
    const vs = Array.from({ length: 200 }, () => r.below(big));
    expect(vs.every((v) => Number.isInteger(v) && v >= 0 && v < big)).toBe(true);
    expect(vs.some((v) => v >= 2 ** 32)).toBe(true);
  });

  it("draws between(lo, hi) inclusive at both ends", () => {
    const r = makeRng(3);
    const vs = Array.from({ length: 500 }, () => r.between(-2, 2));
    expect(new Set(vs)).toEqual(new Set([-2, -1, 0, 1, 2]));
  });

  it("shuffles into a permutation, repeatably", () => {
    const base = Array.from({ length: 50 }, (_, i) => i);
    const a = makeRng(4).shuffle(base);
    expect([...a].sort((x, y) => x - y)).toEqual(base);
    expect(a).not.toEqual(base);
    expect(makeRng(4).shuffle(base)).toEqual(a);
    expect(base[0]).toBe(0); // input untouched
  });
});

describe("initial world IC-1 (section 6.1)", () => {
  const w = initialWorld({ start: "ic1", seed: 1 });

  it("sets every household to 100 units, omega 60, employed", () => {
    expect(w.households).toHaveLength(1000);
    for (const h of w.households) {
      expect(h.money).toBe(100 * UNIT);
      expect(h.omega).toBe(60 * UNIT);
      expect(h.employer).toBeGreaterThanOrEqual(0);
    }
  });

  it("sets every firm: wage 60, price 1.0 per good, 360 goods, d_old 600 goods, 10 workers, buffer 60", () => {
    expect(w.firms).toHaveLength(100);
    for (const f of w.firms) {
      expect(f.wage).toBe(60 * UNIT);
      expect(f.price).toBe(1_000_000); // nanos per milli-good
      expect(f.inventory).toBe(360_000);
      expect(f.dOld).toBe(600_000);
      expect(f.money).toBe(60 * UNIT);
      expect(f.workers).toHaveLength(10);
    }
  });

  it("keeps workers and employers consistent, each household in one firm", () => {
    const listed = w.firms.flatMap((f, i) => f.workers.map((h) => [h, i]));
    expect(listed).toHaveLength(1000);
    expect(new Set(listed.map(([h]) => h)).size).toBe(1000);
    for (const [h, i] of listed) expect(w.households[h].employer).toBe(i);
  });

  it("gives each household 7 distinct sellers, own employer allowed", () => {
    for (const h of w.households) {
      expect(h.sellers).toHaveLength(7);
      expect(new Set(h.sellers).size).toBe(7);
      for (const s of h.sellers) expect(s >= 0 && s < 100).toBe(true);
    }
  });

  it("holds 1000 x 100 + 100 x 60 units in total", () => {
    expect(totalMoney(w)).toBe(106_000 * UNIT);
  });

  it("repeats for the same seed and shuffles workers and sellers per seed", () => {
    expect(initialWorld({ start: "ic1", seed: 1 })).toEqual(w);
    const o = initialWorld({ start: "ic1", seed: 2 });
    expect(o.households.map((h) => h.employer)).not.toEqual(w.households.map((h) => h.employer));
    expect(o.households.map((h) => h.sellers)).not.toEqual(w.households.map((h) => h.sellers));
  });

  it("scales to a small world: H=20, F=3 spreads workers 7/7/6, scales stock, buffer is a tenth of the wage bill", () => {
    const s = initialWorld({ start: "ic1", seed: 1, params: { H: 20, F: 3 } });
    expect(s.households).toHaveLength(20);
    expect(s.firms.map((f) => f.workers.length).sort()).toEqual([6, 7, 7]);
    for (const f of s.firms) {
      const l = f.workers.length;
      expect(f.money).toBe((60 * UNIT * l) / 10);
      expect(f.inventory).toBe(36_000 * l);
      expect(f.dOld).toBe(60_000 * l);
    }
    // fewer than 7 firms: a household links to every firm once
    for (const h of s.households) expect([...h.sellers].sort()).toEqual([0, 1, 2]);
    expect(totalMoney(s)).toBe(20 * 100 * UNIT + (60 * UNIT * 20) / 10);
  });
});

describe("initial world IC-2 (section 6.1)", () => {
  const w = initialWorld({ start: "ic2", seed: 1 });

  it("leaves 10% of households unemployed and the rest in consistent firms", () => {
    const out = w.households.filter((h) => h.employer < 0);
    expect(out).toHaveLength(100);
    const listed = w.firms.flatMap((f, i) => f.workers.map((h) => [h, i]));
    expect(listed).toHaveLength(900);
    for (const [h, i] of listed) expect(w.households[h].employer).toBe(i);
    const sizes = w.firms.map((f) => f.workers.length);
    expect(Math.max(...sizes) - Math.min(...sizes)).toBeLessThanOrEqual(1);
  });

  it("draws omega, wages, money and prices inside the stated ranges", () => {
    for (const h of w.households) {
      expect(h.omega).toBeGreaterThanOrEqual(48 * UNIT);
      expect(h.omega).toBeLessThanOrEqual(72 * UNIT);
      expect(h.money).toBeGreaterThanOrEqual(50 * UNIT);
      expect(h.money).toBeLessThanOrEqual(150 * UNIT);
    }
    for (const f of w.firms) {
      expect(f.wage).toBeGreaterThanOrEqual(48 * UNIT);
      expect(f.wage).toBeLessThanOrEqual(72 * UNIT);
      // 1.05 * w / 63 per good = w * 21 / (20 * 63000) nanos per milli-good
      const implied = (f.wage * 21) / (20 * 63_000);
      expect(f.price).toBeGreaterThanOrEqual(Math.floor(0.9 * implied));
      expect(f.price).toBeLessThanOrEqual(Math.ceil(1.1 * implied));
      expect(f.inventory).toBe(36_000 * f.workers.length);
      expect(f.dOld).toBe(60_000 * f.workers.length);
      expect(f.money).toBe(Math.floor((f.wage * f.workers.length) / 10));
    }
    expect(new Set(w.households.map((h) => h.omega)).size).toBeGreaterThan(500);
    expect(new Set(w.firms.map((f) => f.wage)).size).toBeGreaterThan(50);
    expect(new Set(w.firms.map((f) => f.price)).size).toBeGreaterThan(50);
  });

  it("gives 7 distinct sellers each, and a different draw per seed", () => {
    for (const h of w.households) expect(new Set(h.sellers).size).toBe(7);
    const o = initialWorld({ start: "ic2", seed: 2 });
    expect(o.firms.map((f) => f.wage)).not.toEqual(w.firms.map((f) => f.wage));
    expect(initialWorld({ start: "ic2", seed: 1 })).toEqual(w);
  });

  it("counts every household and firm balance in totalMoney", () => {
    const sum =
      w.households.reduce((a, h) => a + h.money, 0) + w.firms.reduce((a, f) => a + f.money, 0);
    expect(totalMoney(w)).toBe(sum);
  });
});
