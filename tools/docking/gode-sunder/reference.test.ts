import { describe, expect, it } from "vitest";
import { SCHEDULES, simulate } from "./reference.ts";

const UNITS = [36, 36, 18, 30, 36];
const MAX_SURPLUS = [1020, 1020, 258, 750, 544];
const ZIU_SURPLUS = [918, 918, 198, 366, 468];
const markets = [1, 2, 3, 4, 5];

const surplus = (trades: { value: number; cost: number }[]) =>
  trades.reduce((s, t) => s + t.value - t.cost, 0);

describe("SCHEDULES (protocol 3.2)", () => {
  it("has six buyers and six sellers per market with the documented units", () => {
    for (const m of markets) {
      expect(SCHEDULES[m].buyers).toHaveLength(6);
      expect(SCHEDULES[m].sellers).toHaveLength(6);
      expect(SCHEDULES[m].buyers.flat()).toHaveLength(UNITS[m - 1]);
      expect(SCHEDULES[m].sellers.flat()).toHaveLength(UNITS[m - 1]);
    }
    expect(SCHEDULES[1].buyers[5]).toEqual([102, 97, 92, 87, 82, 77]);
    expect(SCHEDULES[1].sellers[0]).toEqual([34, 46, 58, 70, 82, 94]);
    expect(SCHEDULES[3].buyers[2]).toEqual([133, 95, 90]);
    expect(SCHEDULES[4].sellers[3]).toEqual([90, 140, 170, 190, 197]);
    expect(SCHEDULES[5].buyers[0]).toEqual([160, 154, 148, 142, 136, 130]);
    expect(SCHEDULES[5].buyers[3]).toEqual(Array(7).fill(126));
    expect(SCHEDULES[5].sellers[2]).toEqual([100, 106, 112, 118, 124]);
  });
});

describe("simulate", () => {
  it("returns one record per period and is deterministic per seed", () => {
    const a = simulate({ market: 2, rule: "zi_c", periods: 7, seed: 11 });
    const b = simulate({ market: 2, rule: "zi_c", periods: 7, seed: 11 });
    const c = simulate({ market: 2, rule: "zi_c", periods: 7, seed: 12 });
    expect(a).toHaveLength(7);
    expect(b).toEqual(a);
    expect(c).not.toEqual(a);
  });

  it("ZI-C never trades at a loss, and prices lie between cost and value in 1..200", () => {
    for (const m of markets) {
      for (const p of simulate({ market: m, rule: "zi_c", periods: 50, seed: 3 })) {
        for (const t of p.trades) {
          expect(t.value).toBeGreaterThanOrEqual(t.cost);
          expect(t.price).toBeGreaterThanOrEqual(t.cost);
          expect(t.price).toBeLessThanOrEqual(t.value);
          expect(t.price).toBeGreaterThanOrEqual(1);
          expect(t.price).toBeLessThanOrEqual(200);
          expect(Number.isInteger(t.price)).toBe(true);
        }
      }
    }
  });

  it("each trader trades its units in schedule order, buyer/seller indices 0..5", () => {
    for (const m of markets) {
      for (const rule of ["zi_c", "zi_u"] as const) {
        for (const p of simulate({ market: m, rule, periods: 20, seed: 5 })) {
          const nb = Array(6).fill(0);
          const ns = Array(6).fill(0);
          for (const t of p.trades) {
            expect(t.buyer).toBeGreaterThanOrEqual(0);
            expect(t.buyer).toBeLessThanOrEqual(5);
            expect(t.seller).toBeGreaterThanOrEqual(0);
            expect(t.seller).toBeLessThanOrEqual(5);
            expect(t.value).toBe(SCHEDULES[m].buyers[t.buyer][nb[t.buyer]++]);
            expect(t.cost).toBe(SCHEDULES[m].sellers[t.seller][ns[t.seller]++]);
          }
        }
      }
    }
  });

  it("ZI-U trades every unit, so surplus equals Table 2's ZI-U transcription (protocol 3.4b)", () => {
    for (const m of markets) {
      for (const p of simulate({ market: m, rule: "zi_u", periods: 20, seed: 9 })) {
        expect(p.capped).toBe(false);
        expect(p.trades).toHaveLength(UNITS[m - 1]);
        expect(surplus(p.trades)).toBe(ZIU_SURPLUS[m - 1]);
        for (const t of p.trades) {
          expect(t.price).toBeGreaterThanOrEqual(1);
          expect(t.price).toBeLessThanOrEqual(200);
        }
      }
    }
  });

  it("ZI-U makes some money-losing trades in market 4 (budget constraint removed)", () => {
    const ps = simulate({ market: 4, rule: "zi_u", periods: 20, seed: 1 });
    expect(ps.some((p) => p.trades.some((t) => t.value < t.cost))).toBe(true);
  });

  it("ZI-C ends when no feasible trade remains, uncapped, with surplus within 0..max", () => {
    for (const m of markets) {
      for (const p of simulate({ market: m, rule: "zi_c", periods: 30, seed: 21 })) {
        expect(p.capped).toBe(false);
        const nb = Array(6).fill(0);
        const ns = Array(6).fill(0);
        for (const t of p.trades) {
          nb[t.buyer]++;
          ns[t.seller]++;
        }
        const bv = SCHEDULES[m].buyers.map((u, i) => u[nb[i]]).filter((v) => v !== undefined);
        const sc = SCHEDULES[m].sellers.map((u, i) => u[ns[i]]).filter((v) => v !== undefined);
        if (bv.length > 0 && sc.length > 0) {
          expect(Math.max(...bv)).toBeLessThan(Math.min(...sc));
        }
        const s = surplus(p.trades);
        expect(s).toBeGreaterThanOrEqual(0);
        expect(s).toBeLessThanOrEqual(MAX_SURPLUS[m - 1]);
      }
    }
  });

  it("ZI-C market 3 trades at most 12 units and ZI-C beats ZI-U on mean surplus share in market 4", () => {
    const m3 = simulate({ market: 3, rule: "zi_c", periods: 30, seed: 2 });
    for (const p of m3) expect(p.trades.length).toBeLessThanOrEqual(12);
    const c = simulate({ market: 4, rule: "zi_c", periods: 200, seed: 4 });
    const mean = c.reduce((s, p) => s + surplus(p.trades), 0) / c.length;
    expect(mean / 750).toBeGreaterThan(0.9);
  });

  it("the cap limits submissions: cap 1 allows no trade and reports capped", () => {
    for (const rule of ["zi_c", "zi_u"] as const) {
      for (const p of simulate({ market: 1, rule, periods: 5, seed: 6, cap: 1 })) {
        expect(p.trades).toHaveLength(0);
        expect(p.capped).toBe(true);
      }
    }
    for (const p of simulate({ market: 1, rule: "zi_u", periods: 5, seed: 6, cap: 10 })) {
      expect(p.trades.length).toBeLessThanOrEqual(5);
      expect(p.capped).toBe(true);
    }
  });
});
