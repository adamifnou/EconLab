// Tests for the clean-room Lengnick (2013) reference, written from
// docs/docking/lengnick-2013.md alone. Money is in nanos, goods in milli-goods.
import { describe, expect, it } from "vitest";
import {
  buyDay,
  DEFAULTS,
  dailyAmounts,
  endOfMonth,
  decideHiring,
  decidePrice,
  decideWage,
  initialWorld,
  jobSearch,
  jobSearchAll,
  makeRng,
  meanPrice,
  pickWeighted,
  planMonth,
  plannedConsumption,
  produce,
  priceSearch,
  quantitySearch,
  randomOrder,
  quit,
  recordMonthEnd,
  releaseMarked,
  sellerSearch,
  simulate,
  splitProportional,
  totalMoney,
  vacancies,
  type EndStats,
  type Firm,
  type Household,
  type PriceState,
  type SearchStats,
  type WageState,
  type World,
} from "./reference.ts";

const UNIT = 1_000_000_000; // one money unit in nanos

// Complete records for hand-built worlds: say what matters, the rest is empty.
const house = (h: Partial<Household> & Pick<Household, "employer" | "sellers">): Household => ({
  money: 0,
  omega: 0,
  shortfalls: {},
  plan: [],
  planned: 0,
  bought: 0,
  ...h,
});
const firm = (f: Partial<Firm> & Pick<Firm, "workers">): Firm => ({
  money: 0,
  inventory: 0,
  price: 1_000_000,
  wage: UNIT,
  dOld: 0,
  target: f.workers.length,
  fireMarked: -1,
  demand: 0,
  sales: 0,
  ...f,
});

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

  it("rounds the step down, not to nearest: a wage of 1001 nanos moves by 9.0095 on average, up and down", () => {
    // the step is 1001 k / 1e6 with k uniform on 0..19000: mean 9.5095 before rounding, 9.0095 after flooring
    const r = makeRng(21);
    const n = 20000;
    let up = 0;
    let down = 0;
    for (let i = 0; i < n; i++) {
      up += decideWage(firm({ wage: 1001, vacancyLastMonth: true }), r) - 1001;
      down += 1001 - decideWage(firm({ wage: 1001, fullMonths: 24 }), r);
    }
    expect(up / n).toBeGreaterThan(8.9);
    expect(up / n).toBeLessThan(9.12);
    expect(down / n).toBeGreaterThan(8.9);
    expect(down / n).toBeLessThan(9.12);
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
    households: Array.from({ length: workers }, () => house({ employer: 0, sellers: [0] })),
    firms: [firm({ inventory, dOld, workers: Array.from({ length: workers }, (_, i) => i), target })],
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

  it("S5 (oneVacancy): after a release the target is capped at staff + 1; off, it keeps the carry-over", () => {
    // Hand example 3: l=3, target=6, one marked worker released -> l=2, target 5.
    const marked = () => {
      const w = build(3, 500_000, D, 6);
      w.firms[0].fireMarked = 1;
      return w;
    };
    const on = marked();
    releaseMarked(on, 0, { oneVacancy: true });
    expect(on.firms[0].workers).toEqual([0, 2]);
    expect(on.firms[0]).toMatchObject({ target: 3, fireMarked: -1 });
    expect(vacancies(on.firms[0])).toBe(1);

    const off = marked();
    releaseMarked(off, 0, { oneVacancy: false });
    expect(off.firms[0].target).toBe(5);
    expect(vacancies(off.firms[0])).toBe(3);
  });

  it("S5 (oneVacancy): the hire decision adds no second vacancy but still reports hire", () => {
    const opt = { oneVacancy: true };
    // Hand example 1: l=3, target=6, low stock, nobody marked.
    const on = build(3, 0, D, 6);
    releaseMarked(on, 0, opt);
    expect(on.firms[0].target).toBe(4);
    expect(decideHiring(on.firms[0], makeRng(1), opt)).toBe("hire");
    expect(on.firms[0].target).toBe(4);
    expect(vacancies(on.firms[0])).toBe(1);

    const off = build(3, 0, D, 6);
    releaseMarked(off, 0);
    expect(decideHiring(off.firms[0], makeRng(1))).toBe("hire");
    expect(off.firms[0].target).toBe(7);
    expect(vacancies(off.firms[0])).toBe(4);

    // Hand example 2: l=3, target=3, low stock -> the one vacancy opens.
    const fresh = build(3, 0, D, 3);
    expect(decideHiring(fresh.firms[0], makeRng(1), opt)).toBe("hire");
    expect(fresh.firms[0].target).toBe(4);
    expect(vacancies(fresh.firms[0])).toBe(1);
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
});

describe("firm price rule (eqs 8-10, A1, A4)", () => {
  // w = 63 units: mc = w / 63,000 = 1,000,000 nanos per milli-good (A1).
  // Bounds: lower 1.025 mc = 1,025,000; upper 1.15 mc = 1,150,000.
  const W63 = 63 * UNIT;
  const D = 1_000_000;
  const LOW = 100_000; // inventory below 0.25 d_old
  const HIGH = 2_000_000; // inventory above d_old
  const MID = 500_000; // inside the bands
  const st = (price: number, inventory: number, wage = W63): PriceState => ({
    price,
    wage,
    inventory,
    dOld: D,
  });
  const run = (s: PriceState, n: number, seed: number, p?: { thetaPct?: number }) => {
    const r = makeRng(seed);
    return Array.from({ length: n }, () => decidePrice(s, r, p));
  };

  it("raises within [p, p(1+0.02)] when stock is low and p is below the upper bound", () => {
    const ps = run(st(1_000_000, LOW), 3000, 1, { thetaPct: 100 });
    expect(Math.min(...ps)).toBeGreaterThanOrEqual(1_000_000);
    expect(Math.max(...ps)).toBeLessThanOrEqual(1_020_000);
    expect(Math.max(...ps)).toBeGreaterThan(1_019_000);
    expect(ps.filter((p) => p > 1_000_000).length).toBeGreaterThan(2990);
  });

  it("cuts within [p(1-0.02), p] when stock is high and p is above the lower bound", () => {
    const ps = run(st(1_100_000, HIGH), 3000, 2, { thetaPct: 100 });
    expect(Math.max(...ps)).toBeLessThanOrEqual(1_100_000);
    expect(Math.min(...ps)).toBeGreaterThanOrEqual(1_078_000);
    expect(Math.min(...ps)).toBeLessThan(1_079_000);
    expect(ps.filter((p) => p < 1_100_000).length).toBeGreaterThan(2990);
  });

  it("follows the text for the cut branch (A4): a price above the upper bound is cut, not held", () => {
    const ps = run(st(2_000_000, HIGH), 200, 3, { thetaPct: 100 });
    expect(Math.max(...ps)).toBeLessThanOrEqual(2_000_000);
    expect(ps.filter((p) => p < 2_000_000).length).toBeGreaterThan(190);
  });

  it("does not raise at or above the upper bound, and does not cut at or below the lower bound", () => {
    for (const p of run(st(2_000_000, LOW), 200, 4, { thetaPct: 100 })) expect(p).toBe(2_000_000);
    for (const p of run(st(1_000_000, HIGH), 200, 5, { thetaPct: 100 })) expect(p).toBe(1_000_000);
  });

  it("compares bounds exactly: strict at 1.15 mc for a raise, strict at 1.025 mc for a cut", () => {
    for (const p of run(st(1_150_000, LOW), 100, 6, { thetaPct: 100 })) expect(p).toBe(1_150_000);
    expect(Math.max(...run(st(1_149_999, LOW), 500, 6, { thetaPct: 100 }))).toBeGreaterThan(1_149_999);
    for (const p of run(st(1_025_000, HIGH), 100, 7, { thetaPct: 100 })) expect(p).toBe(1_025_000);
    expect(Math.min(...run(st(1_025_001, HIGH), 500, 7, { thetaPct: 100 }))).toBeLessThan(1_025_001);
  });

  it("measures the bounds from the wage (A1): the same price is above the bound for a lower wage", () => {
    // w = 60 units: upper bound 1.15 * 60e9 / 63,000 = 1,095,238.1
    for (const p of run(st(1_100_000, LOW, 60 * UNIT), 100, 8, { thetaPct: 100 })) expect(p).toBe(1_100_000);
    expect(Math.max(...run(st(1_100_000, LOW, 63 * UNIT), 100, 8, { thetaPct: 100 }))).toBeGreaterThan(1_100_000);
  });

  it("leaves the price alone inside the inventory bands, whatever the price", () => {
    for (const p of [900_000, 1_100_000, 3_000_000]) {
      for (const q of run(st(p, MID), 100, 9, { thetaPct: 100 })) expect(q).toBe(p);
      for (const q of run(st(p, D), 100, 9, { thetaPct: 100 })) expect(q).toBe(p); // i = d_old
      for (const q of run(st(p, D / 4), 100, 9, { thetaPct: 100 })) expect(q).toBe(p); // 4i = d_old
    }
  });

  it("adopts a change with probability theta = 0.75 by default", () => {
    const n = 8000;
    const changed = run(st(1_000_000, LOW), n, 10).filter((p) => p !== 1_000_000).length;
    expect(changed / n).toBeGreaterThan(0.72);
    expect(changed / n).toBeLessThan(0.78);
  });

  it("reads theta from params: 0 never adopts, 100 percent always does", () => {
    for (const p of run(st(1_000_000, LOW), 300, 11, { thetaPct: 0 })) expect(p).toBe(1_000_000);
    expect(run(st(1_000_000, LOW), 300, 11, { thetaPct: 100 }).filter((p) => p > 1_000_000).length).toBeGreaterThan(290);
    const n = 6000;
    const some = run(st(1_000_000, LOW), n, 12, { thetaPct: 30 }).filter((p) => p !== 1_000_000).length;
    expect(some / n).toBeGreaterThan(0.27);
    expect(some / n).toBeLessThan(0.33);
  });

  it("draws a new step each time, averaging half the limit (0.01)", () => {
    const ps = run(st(1_000_000, LOW), 4000, 13, { thetaPct: 100 });
    expect(new Set(ps).size).toBeGreaterThan(1000);
    const mean = ps.reduce((a, p) => a + p / 1_000_000 - 1, 0) / ps.length;
    expect(mean).toBeGreaterThan(0.0095);
    expect(mean).toBeLessThan(0.0105);
  });

  it("rounds the price step down, not to nearest: a price of 1001 moves by 10.01 less 0.5 on average", () => {
    // w = 63e6 gives mc = 1000: 1001 is inside the raise range and 1101 inside the cut range
    // the step is p k / 1e6 with k uniform on 0..20000: mean 10.01 and 11.01 before rounding, half a unit less after flooring
    const wage = 63_000_000;
    const r = makeRng(22);
    const n = 20000;
    let up = 0;
    let down = 0;
    for (let i = 0; i < n; i++) {
      up += decidePrice({ price: 1001, wage, inventory: 0, dOld: D }, r, { thetaPct: 100 }) - 1001;
      down += 1101 - decidePrice({ price: 1101, wage, inventory: HIGH, dOld: D }, r, { thetaPct: 100 });
    }
    expect(up / n).toBeGreaterThan(9.41);
    expect(up / n).toBeLessThan(9.61);
    expect(down / n).toBeGreaterThan(10.41);
    expect(down / n).toBeLessThan(10.61);
  });

  it("rounds the step down in both directions: a price of 1000 moves by at most 20", () => {
    for (const p of run(st(1000, LOW, 1_000_000), 500, 14, { thetaPct: 100 })) {
      expect(p).toBeGreaterThanOrEqual(1000);
      expect(p).toBeLessThanOrEqual(1020);
    }
    for (const p of run(st(1000, HIGH, 800_000), 500, 15, { thetaPct: 100 })) {
      expect(p).toBeGreaterThanOrEqual(980);
      expect(p).toBeLessThanOrEqual(1000);
    }
  });
});

describe("household seller search (section 2.2, 8.6, N5, N13, N14)", () => {
  // Hand-built world: firm i has employees[i] workers (ids are irrelevant) and prices[i].
  const net = (prices: number[], employees: number[], links: number[][], shortfalls: Record<number, number>[] = []): World => ({
    households: links.map((sellers, h) =>
      house({ employer: -1, sellers: sellers.slice(), shortfalls: { ...(shortfalls[h] ?? {}) } }),
    ),
    firms: prices.map((price, i) =>
      firm({ price, workers: Array.from({ length: employees[i] }, (_, k) => k) }),
    ),
  });
  const stats = (): SearchStats => ({ fallbacks: 0 });
  const ALWAYS = { psiPricePct: 100, psiQuantPct: 100 };
  const NEVER = { psiPricePct: 0, psiQuantPct: 0 };

  it("starts every household with an empty shortfall record", () => {
    const w = initialWorld({ start: "ic1", seed: 1, params: { H: 20, F: 3 } });
    for (const h of w.households) expect(h.shortfalls).toEqual({});
  });

  describe("pickWeighted (8.6)", () => {
    it("draws in proportion to the weights and never picks a zero weight", () => {
      const items = [{ id: 0, weight: 1 }, { id: 1, weight: 0 }, { id: 2, weight: 3 }];
      const r = makeRng(1);
      const n = 8000;
      const c = [0, 0, 0];
      for (let i = 0; i < n; i++) {
        const p = pickWeighted(items, r)!;
        expect(p.fallback).toBe(false);
        c[p.id]++;
      }
      expect(c[1]).toBe(0);
      expect(c[0] / n).toBeGreaterThan(0.22);
      expect(c[0] / n).toBeLessThan(0.28);
    });

    it("falls back to a uniform draw when every weight is zero, and says so", () => {
      const items = [{ id: 4, weight: 0 }, { id: 7, weight: 0 }, { id: 9, weight: 0 }];
      const r = makeRng(2);
      const seen = new Set<number>();
      for (let i = 0; i < 300; i++) {
        const p = pickWeighted(items, r)!;
        expect(p.fallback).toBe(true);
        seen.add(p.id);
      }
      expect(seen).toEqual(new Set([4, 7, 9]));
    });

    it("returns null for no candidates", () => {
      expect(pickWeighted([], makeRng(3))).toBeNull();
    });
  });

  describe("randomOrder (8.9)", () => {
    it("is a permutation, repeatable per seed and different across seeds", () => {
      const a = randomOrder(30, makeRng(1));
      expect([...a].sort((x, y) => x - y)).toEqual(Array.from({ length: 30 }, (_, i) => i));
      expect(randomOrder(30, makeRng(1))).toEqual(a);
      expect(randomOrder(30, makeRng(2))).not.toEqual(a);
    });

    it("breaks ties by id: equal keys give the identity order", () => {
      const flat = { ...makeRng(1), next: () => 5 };
      expect(randomOrder(6, flat)).toEqual([0, 1, 2, 3, 4, 5]);
    });

    it("puts each id first about equally often", () => {
      const c = [0, 0, 0, 0];
      for (let s = 0; s < 4000; s++) c[randomOrder(4, makeRng(s))[0]]++;
      for (const x of c) {
        expect(x).toBeGreaterThan(850);
        expect(x).toBeLessThan(1150);
      }
    });
  });

  describe("price search", () => {
    it("swaps one random link for an unlinked firm drawn by employees, never a zero-employee firm", () => {
      // linked 0 and 1 at 1.0; unlinked 2 (10 staff) and 3 (0 staff) are both cheaper
      const replaced = new Set<number>();
      const s = stats();
      for (let seed = 0; seed < 300; seed++) {
        const w = net([1_000_000, 1_000_000, 900_000, 800_000], [5, 5, 10, 0], [[0, 1]]);
        expect(priceSearch(w, 0, makeRng(seed), s, ALWAYS)).toBe(true);
        const sel = w.households[0].sellers;
        expect(sel).toHaveLength(2);
        expect(sel).toContain(2);
        expect(sel).not.toContain(3);
        replaced.add(sel.includes(0) ? 1 : 0);
      }
      expect(replaced).toEqual(new Set([0, 1])); // either linked firm can be the one compared
      expect(s.fallbacks).toBe(0);
    });

    it("switches when 100 p_new <= 99 p_old exactly, not otherwise", () => {
      const w = net([1_000_000, 990_000], [5, 5], [[0]]);
      expect(priceSearch(w, 0, makeRng(1), stats(), ALWAYS)).toBe(true);
      expect(w.households[0].sellers).toEqual([1]);
      const x = net([1_000_000, 990_001], [5, 5], [[0]]);
      expect(priceSearch(x, 0, makeRng(1), stats(), ALWAYS)).toBe(false);
      expect(x.households[0].sellers).toEqual([0]);
      const y = net([1_000_000, 1_100_000], [5, 5], [[0]]);
      expect(priceSearch(y, 0, makeRng(1), stats(), ALWAYS)).toBe(false);
    });

    it("searches with probability 0.25 by default and never at 0", () => {
      let hit = 0;
      const n = 8000;
      for (let seed = 0; seed < n; seed++) {
        const w = net([1_000_000, 500_000], [5, 5], [[0]]);
        if (priceSearch(w, 0, makeRng(seed), stats())) hit++;
      }
      expect(hit / n).toBeGreaterThan(0.22);
      expect(hit / n).toBeLessThan(0.28);
      const w = net([1_000_000, 500_000], [5, 5], [[0]]);
      for (let seed = 0; seed < 200; seed++) expect(priceSearch(w, 0, makeRng(seed), stats(), NEVER)).toBe(false);
    });

    it("counts a fallback when no unlinked firm has employees, and still draws uniformly among them", () => {
      const s = stats();
      const got = new Set<number>();
      for (let seed = 0; seed < 50; seed++) {
        const w = net([1_000_000, 500_000, 500_000], [5, 0, 0], [[0]]);
        priceSearch(w, 0, makeRng(seed), s, ALWAYS);
        got.add(w.households[0].sellers[0]);
      }
      expect(s.fallbacks).toBe(50);
      expect(got).toEqual(new Set([1, 2]));
    });

    it("does nothing when the household is linked to every firm", () => {
      const w = net([1_000_000, 500_000], [5, 5], [[0, 1]]);
      const s = stats();
      expect(priceSearch(w, 0, makeRng(1), s, ALWAYS)).toBe(false);
      expect(w.households[0].sellers).toEqual([0, 1]);
      expect(s.fallbacks).toBe(0);
    });
  });

  describe("quantity search (N13, N14)", () => {
    it("does nothing without a shortfall, even at probability 1", () => {
      const w = net([1e6, 1e6, 1e6, 1e6], [5, 5, 5, 5], [[0, 1, 2]]);
      expect(quantitySearch(w, 0, makeRng(1), stats(), ALWAYS)).toBe(false);
      expect(w.households[0].sellers).toEqual([0, 1, 2]);
    });

    it("drops one constrained seller in proportion to its shortfall, never an unconstrained one", () => {
      const n = 4000;
      let dropped1 = 0;
      for (let seed = 0; seed < n; seed++) {
        const w = net([1e6, 1e6, 1e6, 1e6], [5, 5, 5, 5], [[0, 1, 2]], [{ 0: 100, 1: 300 }]);
        expect(quantitySearch(w, 0, makeRng(seed), stats(), ALWAYS)).toBe(true);
        const sel = w.households[0].sellers;
        expect(sel).toHaveLength(3);
        expect(sel).toContain(2);
        expect(sel).toContain(3); // the only unlinked firm
        if (!sel.includes(1)) dropped1++;
      }
      expect(dropped1 / n).toBeGreaterThan(0.72);
      expect(dropped1 / n).toBeLessThan(0.78);
    });

    it("replaces by employees among firms it is not linked to, excluding the one it just dropped", () => {
      const n = 4000;
      const c: Record<number, number> = { 1: 0, 3: 0, 4: 0, 5: 0 };
      for (let seed = 0; seed < n; seed++) {
        // firm 1 is constrained and has 100 staff; unlinked: 3 (30), 4 (10), 5 (0)
        const w = net([1e6, 1e6, 1e6, 1e6, 1e6, 1e6], [5, 100, 5, 30, 10, 0], [[0, 1, 2]], [{ 1: 50 }]);
        quantitySearch(w, 0, makeRng(seed), stats(), ALWAYS);
        const added = w.households[0].sellers.find((f) => ![0, 2].includes(f))!;
        c[added]++;
      }
      expect(c[1]).toBe(0);
      expect(c[5]).toBe(0);
      expect(c[3] / n).toBeGreaterThan(0.72);
      expect(c[3] / n).toBeLessThan(0.78);
    });

    it("replaces the dropped link in the same slot", () => {
      const w = net([1e6, 1e6, 1e6, 1e6], [5, 5, 5, 5], [[0, 1, 2]], [{ 1: 10 }]);
      quantitySearch(w, 0, makeRng(1), stats(), ALWAYS);
      expect(w.households[0].sellers[0]).toBe(0);
      expect(w.households[0].sellers[1]).toBe(3);
      expect(w.households[0].sellers[2]).toBe(2);
    });

    it("acts with probability 0.25 by default and never at 0", () => {
      let hit = 0;
      const n = 8000;
      for (let seed = 0; seed < n; seed++) {
        const w = net([1e6, 1e6, 1e6], [5, 5, 5], [[0, 1]], [{ 0: 10 }]);
        if (quantitySearch(w, 0, makeRng(seed), stats())) hit++;
      }
      expect(hit / n).toBeGreaterThan(0.22);
      expect(hit / n).toBeLessThan(0.28);
      const w = net([1e6, 1e6, 1e6], [5, 5, 5], [[0, 1]], [{ 0: 10 }]);
      for (let seed = 0; seed < 200; seed++) expect(quantitySearch(w, 0, makeRng(seed), stats(), NEVER)).toBe(false);
    });

    it("counts a fallback when no unlinked firm has employees", () => {
      const s = stats();
      for (let seed = 0; seed < 40; seed++) {
        const w = net([1e6, 1e6, 1e6, 1e6], [5, 5, 0, 0], [[0, 1]], [{ 0: 10 }]);
        quantitySearch(w, 0, makeRng(seed), s, ALWAYS);
        expect([2, 3]).toContain(w.households[0].sellers[0]);
      }
      expect(s.fallbacks).toBe(40);
    });
  });

  describe("sellerSearch over all households", () => {
    it("runs every household in random order, keeping 7 distinct links, repeatably per seed", () => {
      const base = initialWorld({ start: "ic1", seed: 3, params: { H: 40, F: 10 } });
      base.households.forEach((h, i) => {
        h.shortfalls = { [h.sellers[0]]: 100 + i };
      });
      for (const f of base.firms) f.price = 1_000_000 - f.workers.length * 1000;
      const a = structuredClone(base);
      const b = structuredClone(base);
      sellerSearch(a, makeRng(1), stats(), ALWAYS);
      sellerSearch(b, makeRng(1), stats(), ALWAYS);
      expect(a).toEqual(b);
      let moved = 0;
      a.households.forEach((h, i) => {
        expect(h.sellers).toHaveLength(7);
        expect(new Set(h.sellers).size).toBe(7);
        for (const f of h.sellers) expect(f >= 0 && f < 10).toBe(true);
        if (h.sellers.join() !== base.households[i].sellers.join()) moved++;
      });
      expect(moved).toBeGreaterThan(30);
    });
  });
});

describe("household job search (section 2.2, A3, N4)", () => {
  // Households are {employer, omega}; firm i pays wages[i] and has open[i] vacancies.
  const jobs = (wages: number[], open: number[], hh: { employer: number; omega: number }[]): World => ({
    households: hh.map((h) => house({ omega: h.omega, employer: h.employer, sellers: [0] })),
    firms: wages.map((wage, i) => {
      const workers = hh.flatMap((h, k) => (h.employer === i ? [k] : []));
      return firm({ wage, workers, target: workers.length + open[i] });
    }),
  });
  const out = (omega: number) => ({ employer: -1, omega });
  const at = (employer: number, omega: number) => ({ employer, omega });

  it("hires an unemployed household into a vacancy paying at least its reservation wage", () => {
    const w = jobs([60 * UNIT], [1], [out(60 * UNIT)]); // wage = omega is enough
    expect(jobSearch(w, 0, makeRng(1))).toBe(true);
    expect(w.households[0].employer).toBe(0);
    expect(w.firms[0].workers).toEqual([0]);
    expect(vacancies(w.firms[0])).toBe(0);
  });

  it("refuses a wage below omega and a firm without a vacancy", () => {
    const low = jobs([60 * UNIT - 1], [1], [out(60 * UNIT)]);
    expect(jobSearch(low, 0, makeRng(1))).toBe(false);
    expect(low.households[0].employer).toBe(-1);
    const full = jobs([90 * UNIT], [0], [out(60 * UNIT)]);
    expect(jobSearch(full, 0, makeRng(1))).toBe(false);
    expect(full.firms[0].workers).toEqual([]);
  });

  it("stops after the first job taken", () => {
    const w = jobs([70 * UNIT, 70 * UNIT, 70 * UNIT], [1, 1, 1], [out(60 * UNIT)]);
    expect(jobSearch(w, 0, makeRng(1))).toBe(true);
    expect(w.firms.reduce((a, f) => a + f.workers.length, 0)).toBe(1);
    expect(w.firms.reduce((a, f) => a + vacancies(f), 0)).toBe(2);
  });

  it("takes the first acceptable vacancy it visits, not the best", () => {
    let low = 0;
    const n = 2000;
    for (let seed = 0; seed < n; seed++) {
      const w = jobs([61 * UNIT, 99 * UNIT], [1, 1], [out(60 * UNIT)]);
      jobSearch(w, 0, makeRng(seed));
      if (w.households[0].employer === 0) low++;
    }
    expect(low / n).toBeGreaterThan(0.46);
    expect(low / n).toBeLessThan(0.54);
  });

  it("visits 5 firms without replacement: with 10 firms and one vacancy it finds it half the time", () => {
    const wages = Array(10).fill(70 * UNIT);
    const open = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let found = 0;
    const n = 4000;
    for (let seed = 0; seed < n; seed++) {
      const w = jobs(wages, open, [out(60 * UNIT)]);
      if (jobSearch(w, 0, makeRng(seed))) found++;
    }
    expect(found / n).toBeGreaterThan(0.46); // with replacement it would be 0.41
    expect(found / n).toBeLessThan(0.54);
  });

  it("reads beta from params and visits each firm once when beta exceeds the firm count", () => {
    const wages = Array(10).fill(70 * UNIT);
    const open = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    for (let seed = 0; seed < 100; seed++) {
      const all = jobs(wages, open, [out(60 * UNIT)]);
      expect(jobSearch(all, 0, makeRng(seed), { beta: 10 })).toBe(true);
      const none = jobs(wages, open, [out(60 * UNIT)]);
      expect(jobSearch(none, 0, makeRng(seed), { beta: 0 })).toBe(false);
    }
    for (let seed = 0; seed < 100; seed++) {
      const few = jobs([70 * UNIT, 70 * UNIT, 70 * UNIT], [0, 0, 1], [out(60 * UNIT)]);
      expect(jobSearch(few, 0, makeRng(seed))).toBe(true); // beta 5 > 3 firms
    }
  });

  it("lets a satisfied employee look with probability 0.1, at one random firm, and take only a strictly higher wage", () => {
    // household at firm 0 (wage 60, omega 50: satisfied); firm 1 pays 61 and has a vacancy
    const n = 8000;
    let moved = 0;
    for (let seed = 0; seed < n; seed++) {
      const w = jobs([60 * UNIT, 61 * UNIT], [0, 1], [at(0, 50 * UNIT)]);
      if (jobSearch(w, 0, makeRng(seed))) moved++;
    }
    // 0.1 to search, then one of the 2 firms (own firm included) at random
    expect(moved / n).toBeGreaterThan(0.04);
    expect(moved / n).toBeLessThan(0.06);

    let always = 0;
    for (let seed = 0; seed < 2000; seed++) {
      const w = jobs([60 * UNIT, 61 * UNIT], [0, 1], [at(0, 50 * UNIT)]);
      if (jobSearch(w, 0, makeRng(seed), { piPct: 100 })) always++;
    }
    expect(always / 2000).toBeGreaterThan(0.46);
    expect(always / 2000).toBeLessThan(0.54);
  });

  it("does not move a satisfied employee for an equal wage", () => {
    for (let seed = 0; seed < 300; seed++) {
      const w = jobs([60 * UNIT, 60 * UNIT], [0, 1], [at(0, 50 * UNIT)]);
      expect(jobSearch(w, 0, makeRng(seed), { piPct: 100 })).toBe(false);
    }
  });

  it("moves a job-changer by a quit that leaves a vacancy and a hire that fills one", () => {
    const w = jobs([60 * UNIT, 70 * UNIT], [0, 1], [at(0, 50 * UNIT), at(0, 50 * UNIT)]);
    for (let seed = 0; !jobSearch(w, 0, makeRng(seed), { piPct: 100 }); seed++);
    expect(w.households[0].employer).toBe(1);
    expect(w.firms[0].workers).toEqual([1]);
    expect(w.firms[0].target).toBe(2);
    expect(vacancies(w.firms[0])).toBe(1);
    expect(w.firms[1].workers).toEqual([0]);
    expect(vacancies(w.firms[1])).toBe(0);
  });

  it("makes an unsatisfied employee (wage below omega) search every month and accept w >= omega only", () => {
    // at firm 0 earning 40 with omega 50; firm 1 vacancy pays 50 (accepted), 49 (above current, below omega)
    let hit = 0;
    const n = 2000;
    for (let seed = 0; seed < n; seed++) {
      const w = jobs([40 * UNIT, 50 * UNIT], [0, 1], [at(0, 50 * UNIT)]);
      if (jobSearch(w, 0, makeRng(seed))) hit++;
    }
    expect(hit / n).toBeGreaterThan(0.46); // probability 1 to search, half the visits hit firm 1
    expect(hit / n).toBeLessThan(0.54);
    for (let seed = 0; seed < 300; seed++) {
      const w = jobs([40 * UNIT, 50 * UNIT - 1], [0, 1], [at(0, 50 * UNIT)]);
      expect(jobSearch(w, 0, makeRng(seed))).toBe(false);
    }
  });

  it("lets a worker marked for firing move away: the new job stays, the old firm still lowers its target at month start", () => {
    // firm 0 marked worker 1 last decision (target 2, two workers); firm 1 has a better vacancy
    const w = jobs([60 * UNIT, 70 * UNIT], [0, 1], [at(0, 50 * UNIT), at(0, 50 * UNIT)]);
    w.firms[0].fireMarked = 1;
    for (let seed = 0; !jobSearch(w, 1, makeRng(seed), { piPct: 100 }); seed++);
    expect(w.households[1].employer).toBe(1);
    expect(vacancies(w.firms[0])).toBe(1); // the quit left a vacancy, as for any quit
    releaseMarked(w, 0);
    expect(w.households[1].employer).toBe(1); // the new job is not cancelled
    expect(w.firms[1].workers).toEqual([1]);
    expect(w.firms[0].workers).toEqual([0]);
    expect(w.firms[0].target).toBe(1); // the fire decision stands
    expect(w.firms[0].fireMarked).toBe(-1);
    expect(vacancies(w.firms[0])).toBe(0);
  });

  describe("jobSearchAll", () => {
    it("serves households in random order: one vacancy goes to each of 10 unemployed about equally", () => {
      let first = 0;
      const n = 3000;
      for (let seed = 0; seed < n; seed++) {
        const w = jobs([70 * UNIT], [1], Array.from({ length: 10 }, () => out(60 * UNIT)));
        jobSearchAll(w, makeRng(seed));
        expect(w.firms[0].workers).toHaveLength(1);
        if (w.firms[0].workers[0] === 0) first++;
      }
      expect(first / n).toBeGreaterThan(0.075);
      expect(first / n).toBeLessThan(0.125);
    });

    it("keeps links consistent and fills no more than the vacancies, repeatably", () => {
      const base = initialWorld({ start: "ic2", seed: 5, params: { H: 100, F: 10 } });
      for (const f of base.firms) f.target += 2;
      const before = base.households.filter((h) => h.employer >= 0).length;
      const a = structuredClone(base);
      const b = structuredClone(base);
      jobSearchAll(a, makeRng(7));
      jobSearchAll(b, makeRng(7));
      expect(a).toEqual(b);
      const listed = a.firms.flatMap((f, i) => f.workers.map((h) => [h, i]));
      expect(new Set(listed.map(([h]) => h)).size).toBe(listed.length);
      for (const [h, i] of listed) expect(a.households[h].employer).toBe(i);
      expect(a.households.filter((h) => h.employer >= 0).length).toBe(listed.length);
      expect(listed.length).toBeGreaterThanOrEqual(before);
      for (const f of a.firms) expect(f.workers.length).toBeLessThanOrEqual(f.target);
    });
  });
});

describe("consumption plan (eqs 11-12, 8.2, 8.3, 8.7)", () => {
  const Q16 = 65536;

  it("rounds the mean seller price to nearest, ties to even", () => {
    expect(meanPrice([1_000_000, 1_000_000, 1_000_000])).toBe(1_000_000);
    expect(meanPrice([1, 2])).toBe(2); // 1.5 -> 2
    expect(meanPrice([2, 3])).toBe(2); // 2.5 -> 2
    expect(meanPrice([1, 1, 2])).toBe(1); // 1.33
    expect(meanPrice([1, 2, 2])).toBe(2); // 1.67
    expect(meanPrice([3, 4])).toBe(4); // 3.5 -> 4
    expect(meanPrice([5])).toBe(5);
  });

  it("plans everything it can afford when it holds under one good (z < 1)", () => {
    // 500 milli-goods = 0.5 good at 1e6 nanos per milli-good
    expect(plannedConsumption(500_000_000, 1_000_000)).toBe(500 * Q16);
    expect(plannedConsumption(0, 1_000_000)).toBe(0);
  });

  it("plans z^0.9 goods otherwise, in Q16 milli-goods, within 1e-9 plus one unit of powf", () => {
    const check = (money: number, price: number) => {
      const goods = money / price / 1000;
      const expected = Math.pow(goods, 0.9) * 1000 * Q16;
      const got = plannedConsumption(money, price);
      expect(Math.abs(got - expected)).toBeLessThanOrEqual(1e-9 * expected + 1);
    };
    check(100 * UNIT, 1_000_000); // z = 100 goods, c = 63.0957
    check(1000 * UNIT, 1_000_000);
    check(87_654_321_012, 1_234_567);
    check(1_000_000_000, 1_000_000); // z = 1 good exactly
    for (let e = 0; e <= 20; e += 0.5) check(Math.round(2 ** e * 1000 * 1_000_000), 1_000_000);
  });

  it("returns an error outside the domain, above 2^20 goods", () => {
    expect(() => plannedConsumption(2 ** 21 * 1000 * 1_000_000, 1_000_000)).toThrow();
  });

  it("splits c over 21 days by cumulative rounding with one phase draw u (8.3)", () => {
    const top = 21 * Q16 - 1;
    const sum = (a: number[]) => a.reduce((x, y) => x + y, 0);
    // 10 milli-goods exactly: always 10 in total, never more than 1 a day
    for (const u of [0, 12345, top]) {
      const a = dailyAmounts(10 * Q16, u);
      expect(a).toHaveLength(21);
      expect(sum(a)).toBe(10);
      expect(a.every((x) => x === 0 || x === 1)).toBe(true);
    }
    // 10.5 milli-goods: 10 for a low phase, 11 for a high one
    expect(sum(dailyAmounts(10 * Q16 + Q16 / 2, 0))).toBe(10);
    expect(sum(dailyAmounts(10 * Q16 + Q16 / 2, top))).toBe(11);
    expect(dailyAmounts(21 * Q16, 777)).toEqual(Array(21).fill(1));
    expect(dailyAmounts(0, 5)).toEqual(Array(21).fill(0));
  });

  describe("planMonth", () => {
    const one = (money: number, prices: number[]): World => ({
      households: [{ money, omega: 0, employer: -1, sellers: prices.map((_, i) => i), shortfalls: { 3: 5 }, plan: [], planned: 0, bought: 9 }],
      firms: prices.map((price) => ({
        money: 0, inventory: 0, price, wage: UNIT, dOld: 0, workers: [], target: 0, fireMarked: -1, demand: 0, sales: 0,
      })),
    });

    it("plans from money and the mean seller price: 21 daily amounts that sum to planned, with unbiased rounding", () => {
      let high = 0;
      const n = 2000;
      for (let seed = 0; seed < n; seed++) {
        const w = one(100 * UNIT, [1_000_000, 1_000_000]);
        planMonth(w, makeRng(seed));
        const h = w.households[0];
        expect(h.plan).toHaveLength(21);
        expect(h.plan.reduce((a, b) => a + b, 0)).toBe(h.planned);
        expect([63095, 63096]).toContain(h.planned); // c = 63095.7344 milli-goods
        if (h.planned === 63096) high++;
        expect(h.bought).toBe(0);
        expect(h.shortfalls).toEqual({});
      }
      expect(high / n).toBeGreaterThan(0.69); // expected 0.7344
      expect(high / n).toBeLessThan(0.78);
    });

    it("uses the rounded mean of the seller prices", () => {
      const a = one(100 * UNIT, [900_000, 1_100_000]);
      const b = one(100 * UNIT, [1_000_000, 1_000_000]);
      planMonth(a, makeRng(1));
      planMonth(b, makeRng(1));
      expect(a.households[0].plan).toEqual(b.households[0].plan);
    });

    it("plans nothing without money", () => {
      const w = one(0, [1_000_000]);
      planMonth(w, makeRng(1));
      expect(w.households[0].planned).toBe(0);
      expect(w.households[0].plan).toEqual(Array(21).fill(0));
    });
  });

  it("starts households and firms with empty plans, counters and sales", () => {
    const w = initialWorld({ start: "ic1", seed: 1, params: { H: 20, F: 3 } });
    for (const h of w.households) expect(h).toMatchObject({ plan: [], planned: 0, bought: 0 });
    for (const f of w.firms) expect(f).toMatchObject({ demand: 0, sales: 0 });
  });
});

describe("daily buying and production (section 2.3, A2, N7, N14)", () => {
  const P = 1_000_000; // nanos per milli-good
  type Buyer = { money: number; sellers: number[]; day?: number; want?: number };
  const shop = (stocks: number[], buyers: Buyer[], price = P): World => ({
    households: buyers.map((b) => {
      const plan = Array(21).fill(0);
      plan[b.day ?? 0] = b.want ?? 100;
      return { money: b.money, omega: 0, employer: -1, sellers: b.sellers, shortfalls: {}, plan, planned: 0, bought: 0 };
    }),
    firms: stocks.map((inventory) => ({
      money: 0, inventory, price, wage: UNIT, dOld: 0, workers: [], target: 0, fireMarked: -1, demand: 0, sales: 0,
    })),
  });

  it("buys the planned amount at the price: money moves, stock falls, sales and demand are recorded", () => {
    const w = shop([1000], [{ money: 10 * UNIT, sellers: [0] }]);
    buyDay(w, 0, makeRng(1));
    expect(w.households[0].money).toBe(10 * UNIT - 100 * P);
    expect(w.firms[0]).toMatchObject({ money: 100 * P, inventory: 900, sales: 100 * P, demand: 100 });
    expect(w.households[0]).toMatchObject({ bought: 100, shortfalls: {} });
  });

  it("reads the plan of the day asked for, and ignores a day with no plan", () => {
    const w = shop([1000], [{ money: 10 * UNIT, sellers: [0], day: 3, want: 40 }]);
    buyDay(w, 0, makeRng(1));
    expect(w.households[0].bought).toBe(0);
    expect(w.firms[0]).toMatchObject({ inventory: 1000, demand: 0, sales: 0 });
    buyDay(w, 3, makeRng(1));
    expect(w.households[0].bought).toBe(40);
    expect(w.firms[0].inventory).toBe(960);
  });

  it("caps demand at what the household can afford, floor(m/p): the request is the capped amount, no shortfall", () => {
    const w = shop([1000], [{ money: 50 * P + 999_999, sellers: [0] }]);
    buyDay(w, 0, makeRng(1));
    expect(w.households[0].money).toBe(999_999);
    expect(w.households[0]).toMatchObject({ bought: 50, shortfalls: {} });
    expect(w.firms[0]).toMatchObject({ demand: 50, sales: 50 * P, inventory: 950 });
  });

  it("sells all it has in a stock-out, never negative, recording the request and the shortfall", () => {
    const w = shop([30], [{ money: 10 * UNIT, sellers: [0] }]);
    buyDay(w, 0, makeRng(1));
    expect(w.firms[0]).toMatchObject({ inventory: 0, demand: 100, sales: 30 * P });
    expect(w.households[0]).toMatchObject({ bought: 30, shortfalls: { 0: 70 } });
  });

  it("accumulates requests and shortfalls over days", () => {
    const w = shop([10], [{ money: 10 * UNIT, sellers: [0] }]);
    w.households[0].plan[1] = 100;
    buyDay(w, 0, makeRng(1));
    buyDay(w, 1, makeRng(2));
    expect(w.households[0]).toMatchObject({ bought: 10, shortfalls: { 0: 190 } });
    expect(w.firms[0]).toMatchObject({ demand: 200, sales: 10 * P });
  });

  it("asks another firm for the rest, visiting sellers in random order without replacement", () => {
    let firstZero = 0;
    const n = 2000;
    for (let seed = 0; seed < n; seed++) {
      const w = shop([30, 1000], [{ money: 10 * UNIT, sellers: [0, 1] }]);
      buyDay(w, 0, makeRng(seed));
      expect(w.households[0].bought).toBe(100);
      expect(w.firms[0].money + w.firms[1].money + w.households[0].money).toBe(10 * UNIT);
      if (w.firms[0].demand > 0) {
        firstZero++; // visited the short firm first: asked 100, got 30, then 70 at firm 1
        expect(w.firms[0]).toMatchObject({ demand: 100, inventory: 0 });
        expect(w.firms[1]).toMatchObject({ demand: 70, inventory: 930 });
        expect(w.households[0].shortfalls).toEqual({ 0: 70 });
      } else {
        expect(w.firms[1]).toMatchObject({ demand: 100, inventory: 900 });
      }
    }
    expect(firstZero / n).toBeGreaterThan(0.46);
    expect(firstZero / n).toBeLessThan(0.54);
  });

  it("stops once 95% of the plan is met (100 bought >= 95 wanted), and not at 94%", () => {
    for (let seed = 0; seed < 200; seed++) {
      const w = shop([95, 1000], [{ money: 10 * UNIT, sellers: [0, 1] }]);
      buyDay(w, 0, makeRng(seed));
      expect(w.firms[0].demand > 0 && w.firms[1].demand > 0).toBe(false);
    }
    let both = 0;
    for (let seed = 0; seed < 200; seed++) {
      const w = shop([94, 1000], [{ money: 10 * UNIT, sellers: [0, 1] }]);
      buyDay(w, 0, makeRng(seed));
      expect(w.households[0].bought).toBe(100);
      if (w.firms[0].demand > 0) {
        both++;
        expect(w.firms[1].demand).toBe(6);
      }
    }
    expect(both).toBeGreaterThan(60);
  });

  it("asks at most n = 7 firms a day, and reads n from params", () => {
    const w = shop(Array(10).fill(1), [{ money: 10 * UNIT, sellers: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] }]);
    buyDay(w, 0, makeRng(1));
    expect(w.households[0].bought).toBe(7);
    const x = shop(Array(10).fill(1), [{ money: 10 * UNIT, sellers: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] }]);
    buyDay(x, 0, makeRng(1), { n: 3 });
    expect(x.households[0].bought).toBe(3);
  });

  it("serves households in random order: with stock for one, each wins about half the time", () => {
    let first = 0;
    const n = 2000;
    for (let seed = 0; seed < n; seed++) {
      const w = shop([100], [{ money: 10 * UNIT, sellers: [0] }, { money: 10 * UNIT, sellers: [0] }]);
      buyDay(w, 0, makeRng(seed));
      expect(w.households[0].bought + w.households[1].bought).toBe(100);
      if (w.households[0].bought === 100) first++;
    }
    expect(first / n).toBeGreaterThan(0.46);
    expect(first / n).toBeLessThan(0.54);
  });

  it("produces 3 goods (3000 milli-goods) per worker per day", () => {
    const w = shop([10, 0], []);
    w.firms[0].workers = [0, 1, 2, 3];
    w.firms[1].workers = [];
    produce(w);
    expect(w.firms[0].inventory).toBe(10 + 4 * 3000);
    expect(w.firms[1].inventory).toBe(0);
  });

  it("conserves money and goods over a whole month of days", () => {
    const w = initialWorld({ start: "ic1", seed: 4, params: { H: 40, F: 10 } });
    const rng = makeRng(5);
    const money = totalMoney(w);
    const stock0 = w.firms.reduce((a, f) => a + f.inventory, 0);
    const staff = w.firms.reduce((a, f) => a + f.workers.length, 0);
    const hh0 = w.households.reduce((a, h) => a + h.money, 0);
    planMonth(w, rng);
    for (let d = 0; d < 21; d++) {
      buyDay(w, d, rng);
      produce(w);
      expect(totalMoney(w)).toBe(money);
      for (const f of w.firms) expect(f.inventory).toBeGreaterThanOrEqual(0);
      for (const h of w.households) expect(h.money).toBeGreaterThanOrEqual(0);
    }
    const bought = w.households.reduce((a, h) => a + h.bought, 0);
    const stock1 = w.firms.reduce((a, f) => a + f.inventory, 0);
    expect(stock1).toBe(stock0 + 21 * 3000 * staff - bought);
    expect(bought).toBeGreaterThan(0);
    const spent = hh0 - w.households.reduce((a, h) => a + h.money, 0);
    expect(w.firms.reduce((a, f) => a + f.sales, 0)).toBe(spent);
    expect(w.firms.reduce((a, f) => a + f.demand, 0)).toBeGreaterThanOrEqual(bought);
    for (const h of w.households) expect(h.bought).toBeLessThanOrEqual(h.planned);
  });
});

describe("end of month (section 2.4, A8, A9, fn 24, 8.5, 8.7)", () => {
  type F = { money: number; wage: number; workers: number[]; fireMarked?: number };
  type H = { money: number; omega: number; employer: number };
  const ledger = (firms: F[], hh: H[]): World => ({
    households: hh.map((h) => ({ ...h, sellers: [0], shortfalls: {}, plan: [], planned: 0, bought: 0 })),
    firms: firms.map((f) => ({
      money: f.money,
      inventory: 0,
      price: 1_000_000,
      wage: f.wage,
      dOld: 0,
      workers: f.workers,
      target: f.workers.length,
      fireMarked: f.fireMarked ?? -1,
      demand: 0,
      sales: 0,
    })),
  });
  const fresh = (): EndStats => ({ cuts: [] });
  const emp = (money: number, omega = 0, employer = 0): H => ({ money, omega, employer });
  const idle = (money: number, omega = 0): H => ({ money, omega, employer: -1 });

  describe("splitProportional (8.5)", () => {
    it("gives exact shares when they are whole numbers", () => {
      expect(splitProportional([1, 1, 2], 8, makeRng(1))).toEqual([2, 2, 4]);
      expect(splitProportional([5, 0, 5], 10, makeRng(2))).toEqual([5, 0, 5]);
    });

    it("always sums to the pool and rounds each share up or down, unbiased", () => {
      // shares 2.5 and 7.5 of a pool of 10
      let up = 0;
      const n = 2000;
      for (let seed = 0; seed < n; seed++) {
        const s = splitProportional([100, 300], 10, makeRng(seed));
        expect(s[0] + s[1]).toBe(10);
        expect([2, 3]).toContain(s[0]);
        if (s[0] === 3) up++;
      }
      expect(up / n).toBeGreaterThan(0.46);
      expect(up / n).toBeLessThan(0.54);
    });

    it("keeps the sum exact at full scale, where products pass 2^53", () => {
      const wants = Array.from({ length: 1000 }, (_, i) => 90 * UNIT + i * 12_345_678);
      const pool = 987_654_321_987;
      const s = splitProportional(wants, pool, makeRng(3));
      expect(s.reduce((a, b) => a + b, 0)).toBe(pool);
      const total = wants.reduce((a, b) => a + b, 0);
      s.forEach((x, i) => expect(Math.abs(x - (pool * wants[i]) / total)).toBeLessThan(1.0001));
    });

    it("pays nothing when nobody holds money", () => {
      expect(splitProportional([0, 0], 50, makeRng(1))).toEqual([0, 0]);
    });
  });

  it("pays every worker the posted wage, keeps a tenth of the wage bill, and shares the rest by money held after wages", () => {
    // firm: 1000, wage 100, workers 0 and 1 -> bill 200, buffer 20, profit 780
    const w = ledger([{ money: 1000, wage: 100, workers: [0, 1] }], [emp(0), emp(0), idle(0)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households.map((h) => h.money)).toEqual([490, 490, 0]); // 100 wage + 390 profit each
    expect(w.firms[0].money).toBe(20);
    expect(totalMoney(w)).toBe(1000);
  });

  it("splits profit in proportion to money held after wages (A9), not before", () => {
    // household 2 holds 200 before; workers 0, 1 hold 0 and get 100 each: shares 100:100:200 of profit 780-ish
    const w = ledger([{ money: 1000, wage: 100, workers: [0, 1] }], [emp(0), emp(0), idle(200)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households[0].money).toBe(100 + 195);
    expect(w.households[1].money).toBe(100 + 195);
    expect(w.households[2].money).toBe(200 + 390);
    expect(totalMoney(w)).toBe(1200);
  });

  it("pays a marked worker like any other, since the link is cut only next month", () => {
    const w = ledger([{ money: 1000, wage: 100, workers: [0, 1], fireMarked: 1 }], [emp(0), emp(0)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households[1].money).toBeGreaterThanOrEqual(100);
    expect(w.households[0].money).toBe(w.households[1].money);
  });

  it("pays no profit at or below the buffer: a loss runs the buffer down", () => {
    const exact = ledger([{ money: 220, wage: 100, workers: [0, 1] }], [emp(0), emp(0)]); // 220 - 200 = 20 = buffer
    endOfMonth(exact, makeRng(1), fresh());
    expect(exact.firms[0].money).toBe(20);
    expect(exact.households.map((h) => h.money)).toEqual([100, 100]);

    const loss = ledger([{ money: 210, wage: 100, workers: [0, 1] }], [emp(0), emp(0)]);
    const s = fresh();
    endOfMonth(loss, makeRng(1), s);
    expect(loss.firms[0].money).toBe(10);
    expect(loss.households.map((h) => h.money)).toEqual([100, 100]);
    expect(loss.firms[0].wage).toBe(100);
    expect(s.cuts).toEqual([]);
  });

  it("covers a wage bill exactly without an emergency", () => {
    const w = ledger([{ money: 200, wage: 100, workers: [0, 1] }], [emp(0), emp(0)]);
    const s = fresh();
    endOfMonth(w, makeRng(1), s);
    expect(w.households.map((h) => h.money)).toEqual([100, 100]);
    expect(w.firms[0]).toMatchObject({ money: 0, wage: 100 });
    expect(s.cuts).toEqual([]);
  });

  it("cuts the pay for the month only by default: floor(m / l) each, the posted wage stays, the remainder stays, the cut is recorded", () => {
    const w = ledger([{ money: 151, wage: 100, workers: [0, 1] }], [emp(0, 80), emp(0, 60)]);
    const s = fresh();
    endOfMonth(w, makeRng(1), s);
    expect(w.households.map((h) => h.money)).toEqual([75, 75]);
    expect(w.firms[0]).toMatchObject({ money: 1, wage: 100 });
    expect(s.cuts).toEqual([{ firm: 0, from: 100, to: 75 }]);
    expect(totalMoney(w)).toBe(151);
    expect(w.households.map((h) => h.omega)).toEqual([80, 75]);
  });

  it("under a lasting cut the posted wage follows the pay, the remainder stays, the cut is recorded", () => {
    const w = ledger([{ money: 151, wage: 100, workers: [0, 1] }], [emp(0), emp(0)]);
    const s = fresh();
    endOfMonth(w, makeRng(1), s, { cut: "lasting" });
    expect(w.households.map((h) => h.money)).toEqual([75, 75]);
    expect(w.firms[0]).toMatchObject({ money: 1, wage: 75 });
    expect(s.cuts).toEqual([{ firm: 0, from: 100, to: 75 }]);
    expect(totalMoney(w)).toBe(151);
  });

  it("pays 0 for the month but keeps the posted wage at 100 by default, recording a cut to 1 nano", () => {
    const w = ledger([{ money: 1, wage: 100, workers: [0, 1] }], [emp(5), emp(5)]);
    const s = fresh();
    endOfMonth(w, makeRng(1), s);
    expect(w.households.map((h) => h.money)).toEqual([5, 5]);
    expect(w.firms[0]).toMatchObject({ money: 1, wage: 100 });
    expect(s.cuts).toEqual([{ firm: 0, from: 100, to: 1 }]);
  });

  it("under a lasting cut pays 0 when even that is nothing, posts a wage of 1 nano, and pays no profit from the crumbs", () => {
    const w = ledger([{ money: 1, wage: 100, workers: [0, 1] }], [emp(5), emp(5)]);
    const s = fresh();
    endOfMonth(w, makeRng(1), s, { cut: "lasting" });
    expect(w.households.map((h) => h.money)).toEqual([5, 5]);
    expect(w.firms[0]).toMatchObject({ money: 1, wage: 1 });
    expect(s.cuts).toEqual([{ firm: 0, from: 100, to: 1 }]);
  });

  it("records every cut in firm order", () => {
    const w = ledger(
      [
        { money: 150, wage: 100, workers: [0, 1] },
        { money: 5000, wage: 100, workers: [2] },
        { money: 30, wage: 60, workers: [3] },
      ],
      [emp(0), emp(0), emp(0, 0, 1), emp(0, 0, 2)],
    );
    const s = fresh();
    endOfMonth(w, makeRng(1), s);
    expect(s.cuts).toEqual([
      { firm: 0, from: 100, to: 75 },
      { firm: 2, from: 60, to: 30 },
    ]);
  });

  it("pays out a firm without workers entirely, its buffer being zero", () => {
    const w = ledger([{ money: 500, wage: 100, workers: [] }], [idle(100), idle(100)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households.map((h) => h.money)).toEqual([350, 350]);
    expect(w.firms[0].money).toBe(0);
  });

  it("keeps profit in the firms when no household holds money", () => {
    const w = ledger([{ money: 1000, wage: 100, workers: [] }], [idle(0), idle(0)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.firms[0].money).toBe(1000);
    expect(w.households.map((h) => h.money)).toEqual([0, 0]);
  });

  it("raises omega to this month's income when income exceeds it, and otherwise leaves it", () => {
    const w = ledger(
      [{ money: 10_000, wage: 100, workers: [0, 1, 2] }],
      [emp(0, 60), emp(0, 100), emp(0, 140)],
    );
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households.map((h) => h.omega)).toEqual([100, 100, 140]);
  });

  it("cuts omega by 10% for a household that was unemployed this month, rounding down", () => {
    const w = ledger([{ money: 0, wage: 100, workers: [] }], [idle(0, 100), idle(0, 1001), idle(0, 1)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households.map((h) => h.omega)).toEqual([90, 900, 0]);
  });

  it("reads the cut from params (kappa)", () => {
    const w = ledger([{ money: 0, wage: 100, workers: [] }], [idle(0, 100)]);
    endOfMonth(w, makeRng(1), fresh(), { kappaPct: 20 });
    expect(w.households[0].omega).toBe(80);
  });

  it("counts a household hired at the month's first search as employed: its omega is not cut", () => {
    const w = ledger([{ money: 10_000, wage: 100, workers: [0] }], [emp(0, 500)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households[0].omega).toBe(500);
  });

  it("does not raise omega on an emergency wage below it", () => {
    const w = ledger([{ money: 40, wage: 100, workers: [0, 1] }], [emp(0, 60), emp(0, 10)]);
    endOfMonth(w, makeRng(1), fresh());
    expect(w.households.map((h) => h.omega)).toEqual([60, 20]); // pay 20 each: second household's omega 10 rises to 20
  });

  it("conserves money exactly over a simulated month, repeatably, leaving firms at or below their buffer", () => {
    const run = () => {
      const w = initialWorld({ start: "ic1", seed: 6, params: { H: 40, F: 10 } });
      const rng = makeRng(7);
      const money = totalMoney(w);
      planMonth(w, rng);
      for (let d = 0; d < 21; d++) {
        buyDay(w, d, rng);
        produce(w);
      }
      const s = fresh();
      endOfMonth(w, rng, s);
      expect(totalMoney(w)).toBe(money);
      for (const h of w.households) expect(h.money).toBeGreaterThanOrEqual(0);
      w.firms.forEach((f, i) => {
        expect(f.money).toBeGreaterThanOrEqual(0);
        if (!s.cuts.some((c) => c.firm === i)) {
          expect(f.money).toBeLessThanOrEqual(Math.floor((f.wage * f.workers.length) / 10));
        }
      });
      return w;
    };
    expect(run()).toEqual(run());
  });
});

describe("simulate (A10 order, section 7 series)", () => {
  const small = { H: 20, F: 3 };
  const tenth = { H: 100, F: 10 }; // 10 workers a firm, the protocol's IC-1 firm exactly

  it("returns one record per measured month with every series, in the right units", () => {
    const rs = simulate({ start: "ic1", seed: 1, burnIn: 2, months: 3, params: small });
    expect(rs).toHaveLength(3);
    for (const r of rs) {
      expect(Object.keys(r).sort()).toEqual(
        [
          "bought",
          "emergencyCuts",
          "fallbacks",
          "firmDemand",
          "firmMoney",
          "firmSizes",
          "householdMoney",
          "output",
          "planned",
          "priceChangeShare",
          "priceIndex",
          "priceIndexWeighted",
          "salesMoney",
          "unemployedEnd",
          "unemployedStart",
          "unsatisfiedDemand",
          "vacancies",
        ].sort(),
      );
      for (const k of ["unemployedStart", "unemployedEnd", "vacancies", "fallbacks"] as const) {
        expect(Number.isInteger(r[k]) && r[k] >= 0).toBe(true);
      }
      expect(r.unemployedStart).toBeLessThanOrEqual(20);
      expect(r.unemployedEnd).toBeLessThanOrEqual(20);
      expect(r.firmSizes).toHaveLength(3);
      expect(r.firmDemand).toHaveLength(3);
      expect(r.firmSizes.reduce((a, b) => a + b, 0) + r.unemployedEnd).toBe(20);
      expect(r.output).toBe(63_000 * (20 - r.unemployedEnd)); // 3 goods x 21 days a worker, milli-goods
      expect(r.priceChangeShare).toBeGreaterThanOrEqual(0);
      expect(r.priceChangeShare).toBeLessThanOrEqual(1);
      expect(r.priceChangeShare * 3).toBeCloseTo(Math.round(r.priceChangeShare * 3), 9);
      expect(r.unsatisfiedDemand).toBeGreaterThanOrEqual(0);
      expect(r.unsatisfiedDemand).toBeLessThanOrEqual(1);
      expect(r.bought).toBeLessThanOrEqual(r.planned);
      expect(r.unsatisfiedDemand).toBeCloseTo(r.planned === 0 ? 0 : (r.planned - r.bought) / r.planned, 12);
      expect(r.priceIndex).toBeGreaterThan(0);
      expect(r.priceIndexWeighted).toBeGreaterThan(0);
      expect(Number.isFinite(r.priceIndex) && Number.isFinite(r.priceIndexWeighted)).toBe(true);
      expect(r.salesMoney).toBeGreaterThanOrEqual(0);
      for (const c of r.emergencyCuts) {
        expect(c.firm >= 0 && c.firm < 3).toBe(true);
        expect(c.from).toBeGreaterThan(c.to);
        expect(c.to).toBeGreaterThanOrEqual(1);
      }
    }
  });

  it("follows the protocol's IC-1 first month: full employment, no vacancy, no price change", () => {
    // stock 360 goods sits inside the bands of d_old 600 goods: nobody hires, fires or reprices
    const [r] = simulate({ start: "ic1", seed: 3, burnIn: 0, months: 1, params: tenth });
    expect(r).toMatchObject({ unemployedStart: 0, unemployedEnd: 0, vacancies: 0, priceChangeShare: 0 });
    expect(r.firmSizes).toEqual(Array(10).fill(10));
    expect(r.output).toBe(63_000 * 100);
    expect(r.priceIndex).toBeCloseTo(1_000_000, 6);
    expect(r.planned).toBeGreaterThan(100 * 63_000); // about 63.1 goods each
    expect(r.planned).toBeLessThan(100 * 63_200);
    expect(r.bought).toBeGreaterThan(0.95 * r.planned);
    expect(r.salesMoney).toBeGreaterThan(0);
  });

  it("follows the protocol's IC-2 first month: the 10% unemployed find no vacancy", () => {
    const [r] = simulate({ start: "ic2", seed: 3, burnIn: 0, months: 1, params: tenth });
    expect(r).toMatchObject({ unemployedStart: 10, unemployedEnd: 10, vacancies: 0 });
  });

  it("leaves burn-in out: the measured months are the tail of one continuous run", () => {
    const all = simulate({ start: "ic1", seed: 4, burnIn: 0, months: 7, params: small });
    const tail = simulate({ start: "ic1", seed: 4, burnIn: 5, months: 2, params: small });
    expect(tail).toHaveLength(2);
    expect(tail).toEqual(all.slice(5));
  });

  it("repeats for the same seed and differs for another", () => {
    const a = simulate({ start: "ic1", seed: 5, burnIn: 0, months: 12, params: tenth });
    expect(simulate({ start: "ic1", seed: 5, burnIn: 0, months: 12, params: tenth })).toEqual(a);
    expect(simulate({ start: "ic1", seed: 6, burnIn: 0, months: 12, params: tenth })).not.toEqual(a);
  });

  it("conserves money exactly every month, from both starts", () => {
    for (const start of ["ic1", "ic2"] as const) {
      const params = { H: 60, F: 6 };
      const total = totalMoney(initialWorld({ start, seed: 8, params }));
      const rs = simulate({ start, seed: 8, burnIn: 0, months: 36, params });
      expect(rs).toHaveLength(36);
      for (const r of rs) {
        expect(r.householdMoney + r.firmMoney).toBe(total);
        expect(r.householdMoney).toBeGreaterThanOrEqual(0);
        expect(r.firmMoney).toBeGreaterThanOrEqual(0);
      }
    }
  });

  it("passes params through: population and firm count set the shapes", () => {
    const a = simulate({ start: "ic1", seed: 2, burnIn: 0, months: 2, params: { H: 30, F: 5 } });
    expect(a[0].firmSizes).toHaveLength(5);
    expect(a[0].firmSizes.reduce((x, y) => x + y, 0) + a[0].unemployedEnd).toBe(30);
    const b = simulate({ start: "ic1", seed: 2, burnIn: 0, months: 2, params: { H: 40, F: 4 } });
    expect(b[0].firmSizes).toHaveLength(4);
    expect(b[0].householdMoney + b[0].firmMoney).toBe(totalMoney(initialWorld({ start: "ic1", seed: 2, params: { H: 40, F: 4 } })));
  });

  it("runs a tenth-scale economy for ten years without collapsing", () => {
    const rs = simulate({ start: "ic1", seed: 11, burnIn: 12, months: 120, params: tenth });
    expect(rs).toHaveLength(120);
    const mean = (f: (r: (typeof rs)[number]) => number) => rs.reduce((a, r) => a + f(r), 0) / rs.length;
    expect(mean((r) => r.unemployedEnd)).toBeLessThan(25); // of 100 households
    expect(mean((r) => r.priceIndex)).toBeGreaterThan(200_000);
    expect(mean((r) => r.priceIndex)).toBeLessThan(5_000_000);
    expect(rs.reduce((a, r) => a + r.bought, 0)).toBeGreaterThan(0);
    for (const r of rs) {
      for (const v of [r.priceIndex, r.priceIndexWeighted, r.unsatisfiedDemand, r.output, r.salesMoney]) {
        expect(Number.isFinite(v)).toBe(true);
      }
      expect(r.unemployedEnd).toBeLessThanOrEqual(100);
      expect(r.vacancies).toBeGreaterThanOrEqual(0);
    }
  });
});

describe("simulate: the month loop, one link at a time (A10)", () => {
  // Hand-built worlds start a run through the `world` seam; the `hook` seam shows the live
  // world at "decided" (after the firms' decisions), "searched" (after household search and
  // planning) and "ended" (after the end of month). Nobody ever accepts a job (omega is far
  // above every wage) unless a test says so, and prices sit above 1.15 mc so they only move
  // when a test lets them.
  const W = 63 * UNIT; // mc = 1,000,000 nanos per milli-good
  type Firm0 = { workers: number[]; inventory: number; dOld: number; price?: number; money?: number };
  type House0 = { sellers: number[]; money?: number; omega?: number; shortfalls?: Record<number, number> };
  const build = (firms: Firm0[], hh: House0[]): World => ({
    households: hh.map((h, i) => ({
      money: h.money ?? 100 * UNIT,
      omega: h.omega ?? 10 * W,
      employer: firms.findIndex((f) => f.workers.includes(i)),
      sellers: h.sellers.slice(),
      shortfalls: { ...(h.shortfalls ?? {}) },
      plan: [],
      planned: 0,
      bought: 0,
    })),
    firms: firms.map((f) => ({
      money: f.money ?? 10_000 * UNIT,
      inventory: f.inventory,
      price: f.price ?? 1_200_000,
      wage: W,
      dOld: f.dOld,
      workers: f.workers,
      target: f.workers.length,
      fireMarked: -1,
      demand: 0,
      sales: 0,
    })),
  });
  const HUGE = 1_000_000_000_000; // a d_old that puts every stock below the lower band
  const both = [0, 1];
  const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);
  const go = (
    world: World,
    months: number,
    seed: number,
    hook?: Parameters<typeof simulate>[0]["hook"],
  ) => simulate({ start: "ic1", seed, burnIn: 0, months, world, hook });

  // 2 firms with 2 workers each (households 0-3), 6 further households without a job.
  const pair = (inventory: number, dOld: number, money = 100 * UNIT) =>
    build(
      [
        { workers: [0, 1], inventory, dOld },
        { workers: [2, 3], inventory, dOld },
      ],
      Array.from({ length: 10 }, () => ({ sellers: both, money })),
    );

  it("rolls the month's requests into d_old, not what was sold", () => {
    // 6,000 milli-goods on day 0 and 6,000 more a day cannot meet ten households' demand
    let demand: number[] = [];
    let sold: number[] = [];
    let dOld: number[] = [];
    go(pair(6000, HUGE), 2, 1, (w, month, stage) => {
      if (stage === "ended" && month === 0) {
        demand = w.firms.map((f) => f.demand);
        sold = w.firms.map((f) => f.sales / f.price);
      }
      if (stage === "decided" && month === 1) dOld = w.firms.map((f) => f.dOld);
    });
    expect(dOld).toEqual(demand);
    expect(demand.every((d, i) => d > sold[i] && sold[i] > 0)).toBe(true);
  });

  it("decides hiring on the rolled d_old: month 1 hires on the initial one, month 2 on month 1's requests", () => {
    // tiny households: demand is far below stock, so month 2 no longer wants workers
    let demand: number[] = [];
    let stock: number[] = [];
    let endV = 0;
    const rs = go(pair(6000, HUGE, 5 * UNIT), 2, 2, (w, month, stage) => {
      if (stage === "ended" && month === 0) {
        demand = w.firms.map((f) => f.demand);
        stock = w.firms.map((f) => f.inventory);
        endV = sum(w.firms.map((f) => Math.max(0, f.target - f.workers.length)));
      }
    });
    expect(rs[0].vacancies).toBe(2); // 4 x 6000 < 1e12 in both firms
    const hires = stock.filter((s, i) => 4 * s < demand[i]).length;
    expect(hires).toBe(0); // on month 1's requests nobody lacks stock
    expect(rs[1].vacancies).toBe(endV + hires); // the two open vacancies carry over, no new one
  });

  it("marks a worker for firing, pays him this month, and releases him at the start of the next", () => {
    const w0 = build(
      [
        { workers: [0, 1, 2, 3], inventory: 1_000_000_000, dOld: 1000 },
        { workers: [4, 5, 6, 7], inventory: 50_000, dOld: 100_000 },
      ],
      Array.from({ length: 8 }, () => ({ sellers: both })),
    );
    let marked = -1;
    let employerAt1 = 0;
    let targetAt1 = 0;
    const rs = go(w0, 2, 3, (w, month, stage) => {
      if (stage === "decided" && month === 0) marked = w.firms[0].fireMarked;
      if (stage === "decided" && month === 1) {
        employerAt1 = w.households[marked].employer;
        targetAt1 = w.firms[0].target;
      }
    });
    expect(marked).toBeGreaterThanOrEqual(0);
    expect(rs[0]).toMatchObject({ unemployedStart: 0, unemployedEnd: 0, firmSizes: [4, 4] });
    expect(employerAt1).toBe(-1);
    expect(targetAt1).toBe(3);
    expect(rs[1].unemployedStart).toBe(1);
    expect(rs[1].firmSizes[0]).toBe(3);
  });

  it("raises the wage of a firm that ended the month with a vacancy, and only that firm's", () => {
    const w0 = build(
      [
        { workers: [0, 1], inventory: 0, dOld: HUGE }, // hires, nobody takes the job
        { workers: [2, 3], inventory: 50_000, dOld: 100_000 }, // inside the bands
      ],
      Array.from({ length: 4 }, () => ({ sellers: both })),
    );
    const wages: number[][] = [];
    go(w0, 2, 4, (w, month, stage) => {
      if (stage === "decided") wages[month] = w.firms.map((f) => f.wage);
    });
    expect(wages[0]).toEqual([W, W]);
    expect(wages[1][0]).toBeGreaterThan(W);
    expect(wages[1][0]).toBeLessThanOrEqual(Math.floor((W * 1_019_000) / 1_000_000));
    expect(wages[1][1]).toBe(W);
  });

  it("counts a price that moved during the month, against its month-start value", () => {
    // firm 0 has no stock and a price below 1.15 mc: it may raise; firm 1 sits inside the bands
    let moved = 0;
    let none = 0;
    const seeds = 40;
    for (let seed = 0; seed < seeds; seed++) {
      const w0 = build(
        [
          { workers: [0, 1], inventory: 0, dOld: 100_000, price: 1_000_000 },
          { workers: [2, 3], inventory: 50_000, dOld: 100_000, price: 1_000_000 },
        ],
        Array.from({ length: 4 }, () => ({ sellers: both })),
      );
      let end: number[] = [];
      const [r] = go(w0, 1, seed, (w, _m, stage) => {
        if (stage === "ended") end = w.firms.map((f) => f.price);
      });
      expect(r.priceChangeShare).toBe(end.filter((p) => p !== 1_000_000).length / 2);
      if (r.priceChangeShare === 0.5) moved++;
      else none++;
    }
    expect(moved + none).toBe(seeds);
    expect(moved / seeds).toBeGreaterThan(0.55); // theta = 0.75
    expect(moved / seeds).toBeLessThan(0.95);
  });

  it("lets last month's shortfall drive the quantity search at the start of this one", () => {
    // 40 households, every one linked to firms 0 and 1; half carry a shortfall at firm 0.
    // Prices are equal, so only quantity search can move a link, and it can only reach firm 2.
    const firms: Firm0[] = [
      { workers: [0, 1], inventory: 1000, dOld: HUGE },
      { workers: [2, 3], inventory: 1000, dOld: HUGE },
      { workers: [4, 5], inventory: 1000, dOld: HUGE },
    ];
    const w0 = build(
      firms,
      Array.from({ length: 40 }, (_, i) => ({ sellers: both, shortfalls: i < 20 ? { 0: 100 } : ({} as Record<number, number>) })),
    );
    let seen: number[][] = [];
    go(w0, 1, 5, (w, _m, stage) => {
      if (stage === "searched") seen = w.households.map((h) => h.sellers);
    });
    const changed = seen.map((s, i) => (s.join() === "0,1" ? -1 : i)).filter((i) => i >= 0);
    expect(changed.length).toBeGreaterThanOrEqual(1);
    expect(changed.length).toBeLessThanOrEqual(12); // about a quarter of 20
    for (const i of changed) {
      expect(i).toBeLessThan(20);
      expect(seen[i]).toEqual([2, 1]);
    }
  });

  it("carries the shortfalls of the month's buying into the next month's quantity search", () => {
    const firms: Firm0[] = [
      { workers: [0, 1], inventory: 1000, dOld: HUGE },
      { workers: [2, 3], inventory: 5_000_000, dOld: HUGE },
      { workers: [4, 5], inventory: 5_000_000, dOld: HUGE },
    ];
    const w0 = build(
      firms,
      Array.from({ length: 40 }, () => ({ sellers: both })),
    );
    let short: Record<number, number>[] = [];
    let before: number[][] = [];
    let after: number[][] = [];
    let prices: number[] = [];
    go(w0, 2, 6, (w, month, stage) => {
      if (stage === "ended" && month === 0) {
        short = w.households.map((h) => ({ ...h.shortfalls }));
        before = w.households.map((h) => h.sellers.slice());
      }
      if (stage === "searched" && month === 1) {
        after = w.households.map((h) => h.sellers.slice());
        prices = w.firms.map((f) => f.price);
      }
    });
    let byShortfall = 0;
    after.forEach((s, i) => {
      s.forEach((f, slot) => {
        const was = before[i][slot];
        if (f === was) return;
        const quantity = (short[i][was] ?? 0) > 0;
        const price = 100 * prices[f] <= 99 * prices[was];
        expect(quantity || price).toBe(true); // nothing else moves a link
        if (quantity) byShortfall++;
      });
    });
    expect(byShortfall).toBeGreaterThanOrEqual(3);
  });

  it("hires the unemployed into the vacancies the firms just opened, in that order", () => {
    // both firms are out of stock: each opens a vacancy; households 4-6 have no job
    const w0 = build(
      [
        { workers: [0, 1], inventory: 0, dOld: HUGE },
        { workers: [2, 3], inventory: 0, dOld: HUGE },
      ],
      Array.from({ length: 7 }, (_, i) => ({ sellers: both, omega: 0 })),
    );
    const [r] = go(w0, 1, 7);
    expect(r).toMatchObject({ unemployedStart: 3, vacancies: 2, unemployedEnd: 1, firmSizes: [3, 3] });
  });

  it("makes goods only after the day's buying: stock of day 0 is what the firm held, nothing more", () => {
    // 2 workers in all, empty stock, far more demand than supply, no band decisions (d_old 0)
    const w0 = build(
      [
        { workers: [0], inventory: 0, dOld: 0 },
        { workers: [1], inventory: 0, dOld: 0 },
      ],
      Array.from({ length: 20 }, () => ({ sellers: both })),
    );
    const [r] = go(w0, 1, 8);
    expect(r.bought).toBe(20 * 3000 * 2); // days 1..20 sell the previous day's output
    expect(sum(r.firmDemand)).toBeGreaterThan(r.bought); // unmet requests count as demand
    expect(r.output).toBe(63_000 * 2);
  });

  it("reports the month's weighted-draw fallbacks", () => {
    // households link to firms 0 and 1; firm 2 has no employees, so price search draws it with weight 0
    const make = (workers2: number[]) =>
      build(
        [
          { workers: [0, 1], inventory: 1000, dOld: HUGE },
          { workers: [2, 3], inventory: 1000, dOld: HUGE },
          { workers: workers2, inventory: 1000, dOld: HUGE },
        ],
        Array.from({ length: 40 + workers2.length }, () => ({ sellers: both })),
      );
    const [r] = go(make([]), 1, 9);
    expect(r.fallbacks).toBeGreaterThanOrEqual(1);
    expect(r.fallbacks).toBeLessThanOrEqual(25); // about a quarter of 40 households
    const [c] = go(make([40, 41]), 1, 9);
    expect(c.fallbacks).toBe(0);
  });

  it("reports each emergency wage cut with the posted wage before and after", () => {
    // a wage of 10,000 units cannot be paid from a month of small sales; firm 1 has no workers
    const w0 = build(
      [
        { workers: [0, 1, 2], inventory: 100_000, dOld: 100_000, money: 0 },
        { workers: [], inventory: 0, dOld: 100_000, money: 0 },
      ],
      Array.from({ length: 6 }, () => ({ sellers: both })),
    );
    w0.firms[0].wage = 10_000 * UNIT;
    const [r] = go(w0, 1, 10);
    expect(r.salesMoney).toBeGreaterThan(0);
    expect(r.emergencyCuts).toEqual([
      { firm: 0, from: 10_000 * UNIT, to: Math.max(Math.floor(r.salesMoney / 3), 1) },
    ]);
  });

  it("passes params.cut to the end of month: by default the posted wage survives an emergency, under lasting it falls", () => {
    const wages = (cut?: "lasting") => {
      const w0 = build(
        [
          { workers: [0, 1, 2], inventory: 100_000, dOld: 100_000, money: 0 },
          { workers: [], inventory: 0, dOld: 100_000, money: 0 },
        ],
        Array.from({ length: 6 }, () => ({ sellers: both })),
      );
      w0.firms[0].wage = 10_000 * UNIT;
      const seen: { month: number; searched: number; ended: number }[] = [];
      let searched = 0;
      const r = simulate({
        start: "ic1",
        seed: 10,
        burnIn: 0,
        months: 1,
        world: w0,
        params: cut ? { cut } : undefined,
        hook: (w, month, stage) => {
          if (stage === "searched") searched = w.firms[0].wage;
          if (stage === "ended") seen.push({ month, searched, ended: w.firms[0].wage });
        },
      });
      expect(r[0].emergencyCuts).not.toEqual([]);
      return seen;
    };
    for (const s of wages()) expect(s.ended).toBe(s.searched);
    expect(wages("lasting").some((s) => s.ended < s.searched)).toBe(true);
  });

  it("indexes prices by unit value: total sales money over total goods sold, not weighted by sales money", () => {
    // no workers, so no production; stock is sold out within the month
    const shop = (stock0: number, stock1: number) =>
      build(
        [
          { workers: [], inventory: stock0, dOld: stock0, price: 1_000_000 },
          { workers: [], inventory: stock1, dOld: stock1, price: 2_000_000 },
        ],
        Array.from({ length: 5 }, () => ({ sellers: both })),
      );
    // 1000 milli-goods at 1.0 and 1000 at 2.0: 3e9 nanos for 2000 milli-goods = 1.5 (sales-money weights would give 1.667)
    const [even] = go(shop(1000, 1000), 1, 20);
    expect(even.salesMoney).toBe(3_000_000_000);
    expect(even.priceIndexWeighted).toBe(1_500_000);
    // 3000 at 1.0 and 1000 at 2.0: 5e9 for 4000 = 1.25 (unweighted mean 1.5, sales-money weights 1.4)
    const [uneven] = go(shop(3000, 1000), 1, 21);
    expect(uneven.salesMoney).toBe(5_000_000_000);
    expect(uneven.priceIndexWeighted).toBe(1_250_000);
    expect(uneven.priceIndex).toBe(1_500_000);
  });

  it("falls back to the unweighted index when nothing was sold", () => {
    const w0 = build(
      [
        { workers: [], inventory: 0, dOld: 0, price: 1_000_000 },
        { workers: [], inventory: 0, dOld: 0, price: 3_000_000 },
      ],
      Array.from({ length: 5 }, () => ({ sellers: both })),
    );
    const [r] = go(w0, 1, 22);
    expect(r.salesMoney).toBe(0);
    expect(r.priceIndexWeighted).toBe(2_000_000);
    expect(r.priceIndex).toBe(2_000_000);
  });

  describe("params reach every rule through simulate", () => {
    const withParams = (
      world: World,
      months: number,
      seed: number,
      params: Parameters<typeof simulate>[0]["params"],
      hook?: Parameters<typeof simulate>[0]["hook"],
    ) => simulate({ start: "ic1", seed, burnIn: 0, months, world, params, hook });

    it("oneVacancy defaults to false and, when on, leaves every firm at most one open vacancy at decided", () => {
      expect(DEFAULTS.oneVacancy).toBe(false);
      const peak = (oneVacancy?: boolean) => {
        let most = 0;
        simulate({
          start: "ic1",
          seed: 1,
          burnIn: 0,
          months: 60,
          params: { H: 200, F: 20, ...(oneVacancy === undefined ? {} : { oneVacancy }) },
          hook: (w, _m, stage) => {
            if (stage === "decided") for (const f of w.firms) most = Math.max(most, vacancies(f));
          },
        });
        return most;
      };
      expect(peak()).toBeGreaterThan(1); // the option is what matters
      expect(peak(true)).toBeLessThanOrEqual(1);
    });

    it("links sets how many sellers each household has, in initialWorld and in simulate", () => {
      for (const links of [3, 4, 10]) {
        const w = initialWorld({ start: "ic1", seed: 1, params: { H: 30, F: 12, links } });
        for (const h of w.households) {
          expect(h.sellers).toHaveLength(links);
          expect(new Set(h.sellers).size).toBe(links);
        }
      }
      let seen: number[] = [];
      simulate({
        start: "ic2",
        seed: 2,
        burnIn: 0,
        months: 1,
        params: { H: 30, F: 12, links: 4 },
        hook: (w, _m, stage) => {
          if (stage === "decided") seen = w.households.map((h) => h.sellers.length);
        },
      });
      expect(seen).toEqual(Array(30).fill(4));
    });

    it("thetaPct 0 stops every price change, thetaPct 100 adopts every one", () => {
      const raise = () =>
        build(
          [
            { workers: [0, 1], inventory: 0, dOld: 100_000, price: 1_000_000 },
            { workers: [2, 3], inventory: 50_000, dOld: 100_000, price: 1_000_000 },
          ],
          Array.from({ length: 4 }, () => ({ sellers: both })),
        );
      for (let seed = 0; seed < 10; seed++) {
        for (const r of withParams(raise(), 3, seed, { thetaPct: 0 })) expect(r.priceChangeShare).toBe(0);
        expect(withParams(raise(), 1, seed, { thetaPct: 100 })[0].priceChangeShare).toBe(0.5);
      }
    });

    it("psiPricePct and psiQuantPct each switch their own search off and on", () => {
      const firms: Firm0[] = [
        { workers: [0, 1], inventory: 1000, dOld: HUGE, price: 1_200_000 },
        { workers: [2, 3], inventory: 1000, dOld: HUGE, price: 1_200_000 },
        { workers: [4, 5], inventory: 1000, dOld: HUGE, price: 1_000_000 },
      ];
      // 40 households linked to firms 0 and 1; the first 20 carry a shortfall at firm 0
      const world = (equalPrices: boolean) => {
        const w = build(
          firms,
          Array.from({ length: 40 }, (_, i) => ({ sellers: [0, 1], shortfalls: i < 20 ? { 0: 100 } : ({} as Record<number, number>) })),
        );
        if (equalPrices) w.firms[2].price = 1_200_000;
        return w;
      };
      const links = (w: World, params: Parameters<typeof simulate>[0]["params"]) => {
        let seen: number[][] = [];
        withParams(w, 1, 3, { thetaPct: 0, ...params }, (x, _m, stage) => {
          if (stage === "searched") seen = x.households.map((h) => h.sellers.slice());
        });
        return seen;
      };
      // both off: nothing moves, whatever the prices and shortfalls
      expect(links(world(false), { psiPricePct: 0, psiQuantPct: 0 })).toEqual(
        Array.from({ length: 40 }, () => [0, 1]),
      );
      // quantity search alone, equal prices: every household with a shortfall drops firm 0 for firm 2
      const q = links(world(true), { psiPricePct: 0, psiQuantPct: 100 });
      q.forEach((s, i) => expect(s).toEqual(i < 20 ? [2, 1] : [0, 1]));
      // price search alone, firm 2 is cheaper: every household swaps one link for firm 2
      const p = links(world(false), { psiPricePct: 100, psiQuantPct: 0 });
      for (const s of p) {
        expect(s).toContain(2);
        expect(s.filter((f) => f === 2)).toHaveLength(1);
      }
    });

    it("piPct 0 stops satisfied employees from looking, but not unsatisfied ones", () => {
      // households 0-4 earn 1.0 and want 1.5 (unsatisfied), 5-9 want nothing; firms 1-5 pay 2.0 and each opens a vacancy
      const world = () => {
        const w = build(
          [
            { workers: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], inventory: 50_000, dOld: 100_000 },
            ...Array.from({ length: 5 }, () => ({ workers: [], inventory: 0, dOld: HUGE })),
          ],
          Array.from({ length: 10 }, (_, i) => ({ sellers: [0, 1], omega: i < 5 ? 1.5 * W : 0 })),
        );
        w.firms.slice(1).forEach((f) => (f.wage = 2 * W));
        return w;
      };
      const movers = (seed: number, piPct: number) => {
        let after: number[] = [];
        withParams(world(), 1, seed, { piPct }, (x, _m, stage) => {
          if (stage === "searched") after = x.households.map((h) => h.employer);
        });
        return after.map((e, i) => (e !== 0 ? i : -1)).filter((i) => i >= 0);
      };
      let satisfiedMoved = 0;
      for (let seed = 0; seed < 10; seed++) {
        const off = movers(seed, 0);
        expect(off.length).toBeGreaterThanOrEqual(2);
        expect(off.every((i) => i < 5)).toBe(true);
        if (movers(seed, 100).some((i) => i >= 5)) satisfiedMoved++;
      }
      expect(satisfiedMoved).toBeGreaterThanOrEqual(8);
    });

    it("beta 0 sends the unemployed to no firm", () => {
      const world = () =>
        build(
          [
            { workers: [0, 1], inventory: 0, dOld: HUGE },
            { workers: [2, 3], inventory: 0, dOld: HUGE },
          ],
          Array.from({ length: 7 }, () => ({ sellers: both, omega: 0 })),
        );
      expect(withParams(world(), 1, 7, { beta: 0 })[0]).toMatchObject({ unemployedStart: 3, unemployedEnd: 3, firmSizes: [2, 2] });
      expect(withParams(world(), 1, 7, { beta: 5 })[0]).toMatchObject({ unemployedEnd: 1, firmSizes: [3, 3] });
    });

    it("kappaPct sets the cut of omega after an unemployed month", () => {
      const omegas = (kappaPct: number) => {
        const seen: number[][] = [];
        withParams(pair(50_000, 100_000), 3, 4, { kappaPct }, (w, month, stage) => {
          if (stage === "ended") seen[month] = w.households.filter((h) => h.employer < 0).map((h) => h.omega);
        });
        return seen;
      };
      expect(omegas(0).flat().every((o) => o === 10 * W)).toBe(true);
      const half = omegas(50);
      expect(half[0].every((o) => o === 5 * W)).toBe(true);
      expect(half[1].every((o) => o === 2.5 * W)).toBe(true);
    });

    it("n limits how many sellers a household asks a day", () => {
      // firm 0 holds nothing, firm 1 holds plenty; with n = 1 half the days are lost on firm 0
      const world = () =>
        build(
          [
            { workers: [], inventory: 0, dOld: 0 },
            { workers: [], inventory: 1_000_000_000, dOld: 1_000_000_000 },
          ],
          [{ sellers: both }],
        );
      for (let seed = 0; seed < 5; seed++) {
        const [all] = withParams(world(), 1, seed, {});
        expect(all.bought).toBeGreaterThanOrEqual(0.95 * all.planned);
        const [one] = withParams(world(), 1, seed, { n: 1 });
        expect(one.bought).toBeLessThan(0.8 * one.planned);
        expect(one.bought).toBeGreaterThan(0);
      }
    });

    it("gamma sets the months of full staffing before a wage cut", () => {
      const world = () =>
        build(
          [{ workers: [0, 1, 2], inventory: 50_000, dOld: 100_000 }],
          Array.from({ length: 3 }, () => ({ sellers: [0] })),
        );
      const wages = (gamma: number | undefined) => {
        const seen: number[] = [];
        withParams(world(), 3, 5, gamma === undefined ? {} : { gamma }, (w, month, stage) => {
          if (stage === "decided") seen[month] = w.firms[0].wage;
        });
        return seen;
      };
      const short = wages(2);
      expect(short[0]).toBe(W);
      expect(short[1]).toBe(W);
      expect(short[2]).toBeLessThan(W); // two full months behind it
      expect(wages(undefined)).toEqual([W, W, W]); // the protocol's 24
    });
  });

  it("reports unsatisfied demand as (planned - bought) / planned: 0.9 when 200 of 2000 milli-goods are bought", () => {
    // 4 households each plan exactly 500 milli-goods (0.5 good of money at 1.2 per milli-good: c = z);
    // the one firm holds 200 and makes nothing, so only 200 are ever bought
    const w0 = build(
      [{ workers: [], inventory: 200, dOld: 200 }],
      Array.from({ length: 4 }, () => ({ sellers: [0], money: 500 * 1_200_000 })),
    );
    const [r] = go(w0, 1, 30);
    expect(r.planned).toBe(2000);
    expect(r.bought).toBe(200);
    expect(r.unsatisfiedDemand).toBeCloseTo(0.9, 12);
  });

  it("records what is in the world at the month's points, month after month", () => {
    const params = { H: 100, F: 10 };
    const starts: number[] = [];
    const opens: number[] = [];
    const ends: ReturnType<typeof snapshot>[] = [];
    function snapshot(w: World) {
      return {
        unemployed: w.households.filter((h) => h.employer < 0).length,
        prices: w.firms.map((f) => f.price),
        sizes: w.firms.map((f) => f.workers.length),
        demand: w.firms.map((f) => f.demand),
        hhMoney: sum(w.households.map((h) => h.money)),
        firmMoney: sum(w.firms.map((f) => f.money)),
        planned: sum(w.households.map((h) => h.planned)),
        bought: sum(w.households.map((h) => h.bought)),
        sales: sum(w.firms.map((f) => f.sales)),
      };
    }
    const start = initialWorld({ start: "ic2", seed: 12, params });
    const initialPrices = start.firms.map((f) => f.price);
    const rs = simulate({
      start: "ic2",
      seed: 12,
      burnIn: 0,
      months: 10,
      params,
      hook: (w, month, stage) => {
        if (stage === "decided") {
          starts[month] = w.households.filter((h) => h.employer < 0).length;
          opens[month] = sum(w.firms.map((f) => Math.max(0, f.target - f.workers.length)));
        }
        if (stage === "ended") ends[month] = snapshot(w);
      },
    });
    expect(rs).toHaveLength(10);
    rs.forEach((r, m) => {
      const e = ends[m];
      const before = m === 0 ? initialPrices : ends[m - 1].prices;
      expect(r.unemployedStart).toBe(starts[m]);
      expect(r.vacancies).toBe(opens[m]);
      expect(r.unemployedEnd).toBe(e.unemployed);
      expect(r.priceIndex).toBe(sum(e.prices) / 10);
      expect(r.firmSizes).toEqual(e.sizes);
      expect(r.firmDemand).toEqual(e.demand);
      expect(r.priceChangeShare).toBe(e.prices.filter((p, i) => p !== before[i]).length / 10);
      expect(r.householdMoney).toBe(e.hhMoney);
      expect(r.firmMoney).toBe(e.firmMoney);
      expect(r.planned).toBe(e.planned);
      expect(r.bought).toBe(e.bought);
      expect(r.salesMoney).toBe(e.sales);
      expect(r.output).toBe(63_000 * (100 - e.unemployed));
      expect(r.unsatisfiedDemand).toBeCloseTo((e.planned - e.bought) / e.planned, 12);
    });
    expect(rs.some((r) => r.firmDemand.some((d) => d > 0))).toBe(true);
  });
});
