// Tests for the clean-room Lengnick (2013) reference, written from
// docs/docking/lengnick-2013.md alone. Money is in nanos, goods in milli-goods.
import { describe, expect, it } from "vitest";
import {
  decideHiring,
  decideWage,
  initialWorld,
  makeRng,
  quit,
  recordMonthEnd,
  releaseMarked,
  startOfMonthHiring,
  totalMoney,
  vacancies,
  type WageState,
  type World,
} from "./reference.ts";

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

describe("firm wage rule (eq 5, N2)", () => {
  const W = 60 * UNIT;
  const firm = (over: Partial<WageState> = {}): WageState => ({
    wage: W,
    vacancyLastMonth: false,
    fullMonths: 0,
    ...over,
  });

  it("raises the wage within [w, w(1+0.019)] when a vacancy was open last month", () => {
    const r = makeRng(1);
    const ws = Array.from({ length: 2000 }, () => decideWage(firm({ vacancyLastMonth: true }), r));
    expect(Math.min(...ws)).toBeGreaterThanOrEqual(W);
    expect(Math.max(...ws)).toBeLessThanOrEqual(Math.floor((W * 1_019_000) / 1_000_000));
    expect(Math.max(...ws)).toBeGreaterThan(W * 1.018); // the range is used up to its top
    expect(ws.filter((w) => w > W).length).toBeGreaterThan(1990);
  });

  it("takes its step from one between(0, 19000) draw: w + floor(w*k/1e6)", () => {
    const k = makeRng(9).between(0, 19000);
    expect(decideWage(firm({ vacancyLastMonth: true }), makeRng(9))).toBe(W + Math.floor((W * k) / 1_000_000));
  });

  it("averages half the limit: mean relative step 0.0095, up and down alike", () => {
    const r = makeRng(2);
    const n = 5000;
    let up = 0;
    let down = 0;
    for (let i = 0; i < n; i++) {
      up += decideWage(firm({ vacancyLastMonth: true }), r) / W - 1;
      down += 1 - decideWage(firm({ fullMonths: 24 }), r) / W;
    }
    expect(up / n).toBeGreaterThan(0.0093);
    expect(up / n).toBeLessThan(0.0097);
    expect(down / n).toBeGreaterThan(0.0093);
    expect(down / n).toBeLessThan(0.0097);
  });

  it("lowers the wage within [w(1-0.019), w] after 24 full months", () => {
    const r = makeRng(3);
    const ws = Array.from({ length: 2000 }, () => decideWage(firm({ fullMonths: 24 }), r));
    expect(Math.max(...ws)).toBeLessThanOrEqual(W);
    expect(Math.min(...ws)).toBeGreaterThanOrEqual(W - Math.floor((W * 19_000) / 1_000_000));
    expect(Math.min(...ws)).toBeLessThan(W * 0.982);
    expect(ws.filter((w) => w < W).length).toBeGreaterThan(1990);
  });

  it("leaves the wage alone after 23 full months, and with no history", () => {
    const r = makeRng(4);
    expect(decideWage(firm({ fullMonths: 23 }), r)).toBe(W);
    expect(decideWage(firm(), r)).toBe(W);
  });

  it("keeps cutting every month while the window holds (sliding)", () => {
    const r = makeRng(5);
    const ws = Array.from({ length: 200 }, () => decideWage(firm({ fullMonths: 60 }), r));
    expect(ws.filter((w) => w < W).length).toBeGreaterThan(190);
  });

  it("lets a raise win over a cut", () => {
    const r = makeRng(6);
    const ws = Array.from({ length: 200 }, () => decideWage(firm({ vacancyLastMonth: true, fullMonths: 40 }), r));
    expect(Math.min(...ws)).toBeGreaterThanOrEqual(W);
    expect(ws.filter((w) => w > W).length).toBeGreaterThan(190);
  });

  it("reads gamma from params", () => {
    const r = makeRng(7);
    expect(decideWage(firm({ fullMonths: 2 }), r, { gamma: 3 })).toBe(W);
    expect(decideWage(firm({ fullMonths: 3 }), r, { gamma: 3 })).toBeLessThanOrEqual(W);
    const ws = Array.from({ length: 100 }, () => decideWage(firm({ fullMonths: 3 }), r, { gamma: 3 }));
    expect(ws.filter((w) => w < W).length).toBeGreaterThan(90);
  });

  it("rounds the step down in both directions: a wage of 1000 nanos moves by at most 19", () => {
    const r = makeRng(8);
    for (let i = 0; i < 500; i++) {
      expect(decideWage(firm({ wage: 1000, vacancyLastMonth: true }), r)).toBeLessThanOrEqual(1019);
      expect(decideWage(firm({ wage: 1000, fullMonths: 24 }), r)).toBeGreaterThanOrEqual(981);
    }
  });

  it("records month end: an open vacancy resets the full-month count, none adds one", () => {
    const f = firm();
    recordMonthEnd(f, 0);
    recordMonthEnd(f, 0);
    expect(f).toMatchObject({ vacancyLastMonth: false, fullMonths: 2 });
    recordMonthEnd(f, 3);
    expect(f).toMatchObject({ vacancyLastMonth: true, fullMonths: 0 });
    recordMonthEnd(f, 0);
    expect(f).toMatchObject({ vacancyLastMonth: false, fullMonths: 1 });
  });

  it("cuts only after 24 consecutive empty-vacancy months, one gap restarts the count", () => {
    const f = firm();
    const r = makeRng(10);
    for (let m = 0; m < 23; m++) recordMonthEnd(f, 0);
    expect(decideWage(f, r)).toBe(W);
    recordMonthEnd(f, 1); // a vacancy appears in month 24
    expect(decideWage(f, r)).toBeGreaterThanOrEqual(W);
    for (let m = 0; m < 23; m++) recordMonthEnd(f, 0);
    expect(decideWage(f, r)).toBe(W); // only 23 since the gap
    recordMonthEnd(f, 0);
    const ws = Array.from({ length: 100 }, () => decideWage(f, r));
    expect(ws.filter((w) => w < W).length).toBeGreaterThan(90);
  });
});

describe("hiring and firing (eqs 6-7, N1, N3, fn 18)", () => {
  // Hand-built world: firm 0 has workers 0..workers-1; every household is employed there.
  const build = (workers: number, inventory: number, dOld: number, target = workers): World => ({
    households: Array.from({ length: workers }, () => ({
      money: 0,
      omega: 0,
      employer: 0,
      sellers: [0],
    })),
    firms: [
      {
        money: 0,
        inventory,
        price: 1_000_000,
        wage: UNIT,
        dOld,
        workers: Array.from({ length: workers }, (_, i) => i),
        target,
        fireMarked: -1,
      },
    ],
  });
  const D = 1_000_000; // d_old of 1000 goods

  it("starts every firm with target employment equal to its workers and nobody marked", () => {
    for (const start of ["ic1", "ic2"] as const) {
      const w = initialWorld({ start, seed: 1, params: { H: 20, F: 3 } });
      for (const f of w.firms) expect(f).toMatchObject({ target: f.workers.length, fireMarked: -1 });
    }
  });

  it("counts a vacancy as target minus workers, never below zero", () => {
    expect(vacancies(build(3, 0, 0, 5).firms[0])).toBe(2);
    expect(vacancies(build(3, 0, 0, 3).firms[0])).toBe(0);
    expect(vacancies(build(3, 0, 0, 2).firms[0])).toBe(0);
  });

  it("opens one vacancy at once when inventory is below a quarter of d_old (4i < d)", () => {
    const w = build(4, 249_999, D);
    expect(decideHiring(w.firms[0], makeRng(1))).toBe("hire");
    expect(w.firms[0].target).toBe(5);
    expect(vacancies(w.firms[0])).toBe(1);
    expect(w.firms[0].fireMarked).toBe(-1);
    expect(w.firms[0].workers).toHaveLength(4);
  });

  it("does nothing exactly at the lower band (4i = d) and at the upper band (i = d)", () => {
    for (const inv of [250_000, 600_000, D]) {
      const w = build(4, inv, D);
      expect(decideHiring(w.firms[0], makeRng(1))).toBe("none");
      expect(w.firms[0]).toMatchObject({ target: 4, fireMarked: -1 });
    }
  });

  it("marks one random worker for firing when inventory is above d_old, without yet changing target or staff", () => {
    const marked = new Set<number>();
    for (let seed = 0; seed < 300; seed++) {
      const w = build(4, D + 1, D);
      expect(decideHiring(w.firms[0], makeRng(seed))).toBe("fire");
      const m = w.firms[0].fireMarked;
      expect(m >= 0 && m < 4).toBe(true);
      expect(w.firms[0].target).toBe(4);
      expect(w.firms[0].workers).toEqual([0, 1, 2, 3]);
      expect(w.households[m].employer).toBe(0); // still employed this month
      marked.add(m);
    }
    expect(marked.size).toBe(4);
  });

  it("cannot fire in a firm without workers", () => {
    const w = build(0, D + 1, D);
    expect(decideHiring(w.firms[0], makeRng(1))).toBe("none");
    expect(w.firms[0]).toMatchObject({ target: 0, fireMarked: -1 });
  });

  it("makes at most one decision per month and keeps carry-over vacancies", () => {
    const w = build(3, 0, D, 5); // 2 vacancies already open, stock empty
    decideHiring(w.firms[0], makeRng(1));
    expect(w.firms[0].target).toBe(6);
    expect(vacancies(w.firms[0])).toBe(3);
    const q = build(3, 500_000, D, 5); // inside the bands: nothing new, the 2 carry over
    expect(decideHiring(q.firms[0], makeRng(1))).toBe("none");
    expect(vacancies(q.firms[0])).toBe(2);
  });

  it("releases the marked worker at the start of the next month: link cut, target lowered by 1", () => {
    const w = build(4, D + 1, D);
    decideHiring(w.firms[0], makeRng(2));
    const m = w.firms[0].fireMarked;
    releaseMarked(w, 0);
    expect(w.firms[0].workers).toHaveLength(3);
    expect(w.firms[0].workers).not.toContain(m);
    expect(w.households[m].employer).toBe(-1);
    expect(w.firms[0]).toMatchObject({ target: 3, fireMarked: -1 });
    expect(vacancies(w.firms[0])).toBe(0);
  });

  it("releases nothing when nobody is marked", () => {
    const w = build(4, 500_000, D);
    releaseMarked(w, 0);
    expect(w.firms[0].workers).toEqual([0, 1, 2, 3]);
    expect(w.firms[0].target).toBe(4);
  });

  it("removes a quitting worker, leaving a vacancy and the target unchanged", () => {
    const w = build(4, 500_000, D);
    quit(w, 2);
    expect(w.firms[0].workers).toEqual([0, 1, 3]);
    expect(w.households[2].employer).toBe(-1);
    expect(w.firms[0].target).toBe(4);
    expect(vacancies(w.firms[0])).toBe(1);
  });

  it("start of month: cuts the marked link before deciding, so a new fire picks only remaining workers", () => {
    const w = build(4, D + 1, D);
    decideHiring(w.firms[0], makeRng(3));
    const old = w.firms[0].fireMarked;
    const seen = new Set<number>();
    for (let seed = 0; seed < 100; seed++) {
      const c = structuredClone(w);
      startOfMonthHiring(c, makeRng(seed));
      expect(c.firms[0].workers).toHaveLength(3);
      expect(c.firms[0].workers).not.toContain(old);
      expect(c.households[old].employer).toBe(-1);
      expect(c.firms[0].workers).toContain(c.firms[0].fireMarked);
      expect(c.firms[0].target).toBe(3); // the earlier fire lowered it; the new one waits a month
      seen.add(c.firms[0].fireMarked);
    }
    expect(seen.size).toBe(3);
  });

  it("start of month: a released worker and a low-stock hire leave one vacancy", () => {
    const w = build(5, D + 1, D);
    decideHiring(w.firms[0], makeRng(4));
    w.firms[0].inventory = 0; // stock sold out meanwhile
    startOfMonthHiring(w, makeRng(5));
    expect(w.firms[0].workers).toHaveLength(4);
    expect(w.firms[0].target).toBe(5);
    expect(vacancies(w.firms[0])).toBe(1);
  });
});
