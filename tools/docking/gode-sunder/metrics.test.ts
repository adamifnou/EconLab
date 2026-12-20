import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { dispersion, efficiency, periodsOf, rmsdBySequence, rmsdLastThird, schedulesOf } from "./metrics.ts";

// Everything is hand-worked from the protocol (sections 3, 5 A9/A12/A13, 8). The manifest is passed as parsed JSON.

type Trade = { buyer: number; seller: number; price: number; value: number; cost: number };
const trade = (price: number, value = 200, cost = 0, buyer = 0, seller = 0): Trade => ({
  buyer, seller, price, value, cost,
});

const group = (entity_type: string, count: number, limits: string) => ({
  entity_type,
  count,
  values: [
    ["money", { Integer: 0 }],
    ["limits", { String: limits }],
  ],
  stocks: [],
});
const manifestOf = (...groups: ReturnType<typeof group>[]) => ({ initial: groups });

const MARKET3 = {
  buyers: Array.from({ length: 6 }, () => [133, 95, 90]),
  sellers: Array.from({ length: 6 }, () => [90, 95, 100]),
};

describe("schedulesOf", () => {
  it("reads the limits of each side in manifest entity order, groups expanded by count", () => {
    const manifest = manifestOf(
      group("buyer", 2, "10 6"),
      group("buyer", 1, "8"),
      group("seller", 1, "3 5"),
      group("seller", 2, "4"),
    );
    expect(schedulesOf(manifest)).toEqual({
      buyers: [[10, 6], [10, 6], [8]],
      sellers: [[3, 5], [4], [4]],
    });
  });

  it("reads market 3's manifest as six buyers 133 95 90 and six sellers 90 95 100", () => {
    const text = readFileSync(
      new URL("../../../docs/docking/gode-sunder-1993/market-3.json", import.meta.url),
      "utf8",
    );
    expect(schedulesOf(JSON.parse(text))).toEqual(MARKET3);
  });
});

// Two buyers (entity ids 0, 1) and two sellers (ids 2, 3).
const small = manifestOf(
  group("buyer", 1, "10 6"),
  group("buyer", 1, "8"),
  group("seller", 1, "3 5"),
  group("seller", 1, "4"),
);
const SMALL = { buyers: [[10, 6], [8]], sellers: [[3, 5], [4]] };

const tradeRecord = (scenario: string, tick: number, buyer: number, seller: number, price: number, value: number, cost: number) => ({
  scenario, seed: 1, tick, kind: "trade", related: [buyer, seller],
  changes: [
    [buyer, "money", -price], [buyer, "surplus", value - price], [buyer, "units", 1],
    [seller, "money", price], [seller, "surplus", price - cost], [seller, "units", -1],
  ],
});

describe("periodsOf", () => {
  it("makes one period per tick from trade and cap records of the scenario, empty ticks included", () => {
    const output = {
      events: [
        tradeRecord("zi_c", 1, 0, 2, 6, 10, 3),
        tradeRecord("other", 1, 0, 2, 9, 10, 3),
        tradeRecord("zi_c", 1, 1, 3, 7, 8, 4),
        { scenario: "zi_c", seed: 1, tick: 3, kind: "cap", related: [], changes: [] },
        tradeRecord("zi_c", 3, 0, 2, 5, 10, 3),
      ],
    };
    expect(periodsOf(output, small, "zi_c", 3)).toEqual([
      { trades: [{ buyer: 0, seller: 0, price: 6, value: 10, cost: 3 }, { buyer: 1, seller: 1, price: 7, value: 8, cost: 4 }], capped: false },
      { trades: [], capped: false },
      { trades: [{ buyer: 0, seller: 0, price: 5, value: 10, cost: 3 }], capped: true },
    ]);
  });
});

describe("efficiency", () => {
  it("is the realised surplus over the maximum surplus, as integers", () => {
    // Max: values 10, 8, 6 against costs 3, 4, 5 give 7 + 4 + 1 = 12. Realised: (10-3) + (8-4) = 11.
    const period = { trades: [trade(6, 10, 3), trade(7, 8, 4, 1, 1)], capped: false };
    expect(efficiency(period, SMALL)).toEqual({ realised: 11, max: 12 });
  });

  it("an empty period realises 0", () => {
    expect(efficiency({ trades: [], capped: false }, SMALL)).toEqual({ realised: 0, max: 12 });
  });

  it("counts a loss-making trade negatively", () => {
    // 5 - 9 = -4
    expect(efficiency({ trades: [trade(7, 5, 9)], capped: false }, SMALL).realised).toBe(-4);
  });

  it("market 3's maximum surplus is 258 (zero-surplus ranks add 0, negative ranks are left out)", () => {
    // Six pairs 133 - 90 = 43 each; then 95 - 95 = 0 and 90 - 100 = -10 are not counted.
    expect(efficiency({ trades: [], capped: false }, MARKET3).max).toBe(258);
  });

  it("leaves out ranks whose value is below the cost", () => {
    // values 10, 2 and costs 3, 6: only 10 - 3 = 7.
    expect(efficiency({ trades: [], capped: false }, { buyers: [[10, 2]], sellers: [[3, 6]] }).max).toBe(7);
  });
});

describe("rmsdLastThird", () => {
  const prices = [100, 100, 100, 100, 95, 101, 107];

  it("takes the last ceil(n/3) trades: 7 trades -> 3, deviations -5, 1, 7 -> sqrt(75/3) = 5", () => {
    const period = { trades: prices.map((p) => trade(p)), capped: false };
    expect(rmsdLastThird(period, 100)).toBeCloseTo(5, 9);
  });

  it("a single trade is its own last third", () => {
    expect(rmsdLastThird({ trades: [trade(93)], capped: false }, 100)).toBeCloseTo(7, 9);
  });

  it("is null with no trades", () => {
    expect(rmsdLastThird({ trades: [], capped: false }, 100)).toBeNull();
  });

  it("can drop zero-surplus trades first", () => {
    // Appended: a trade with value = cost at price 100.
    const period = { trades: [...prices.map((p) => trade(p)), trade(100, 100, 100)], capped: false };
    // Kept: n = 8, last 3 are 101, 107, 100: sqrt((1 + 49 + 0)/3) = 4.0825.
    expect(rmsdLastThird(period, 100)).toBeCloseTo(Math.sqrt(50 / 3), 9);
    // Dropped: n = 7 again, answer 5.
    expect(rmsdLastThird(period, 100, { dropZeroSurplus: true })).toBeCloseTo(5, 9);
  });
});

describe("dispersion", () => {
  // Equilibrium price 95. Each buyer's theoretical profit: 133 - 95 = 38 (the 95 and 90 units are not above 95).
  // Each seller's: 95 - 90 = 5. Twelve traders, so n = 12.
  it("is sqrt(sum of squared gaps / 12) over buyers and sellers pooled", () => {
    // Buyer 0 earns 133 - 100 = 33, buyer 1 earns 38; seller 0 earns 100 - 90 = 10, seller 1 earns 5; the rest 0.
    const period = {
      trades: [trade(100, 133, 90, 0, 0), trade(95, 133, 90, 1, 1)],
      capped: false,
    };
    // Gaps: 25 + 0 + 4 * 1444 buyers; 25 + 0 + 4 * 25 sellers = 5926. 5926 / 12 = 493.8333.
    expect(dispersion(period, MARKET3, 95)).toBeCloseTo(Math.sqrt(5926 / 12), 9);
  });

  it("an empty period has every profit 0", () => {
    // 6 * 1444 + 6 * 25 = 8814; 8814 / 12 = 734.5.
    expect(dispersion({ trades: [], capped: false }, MARKET3, 95)).toBeCloseTo(Math.sqrt(8814 / 12), 9);
  });
});

describe("rmsdBySequence", () => {
  it("is the root mean square deviation of the n-th trade across periods, dropping n seen in fewer than 2 periods", () => {
    const period = (...p: number[]) => ({ trades: p.map((x) => trade(x)), capped: false });
    const periods = [period(100, 110, 90), period(104, 94), period(100)];
    // seq 1: deviations 0, 4, 0 -> sqrt(16/3). seq 2: 10 and -6 -> sqrt(136/2). seq 3: one period, dropped.
    const out = rmsdBySequence(periods, 100);
    expect(out.map((r) => r.seq)).toEqual([1, 2]);
    expect(out[0].rmsd).toBeCloseTo(Math.sqrt(16 / 3), 9);
    expect(out[1].rmsd).toBeCloseTo(Math.sqrt(68), 9);
  });
});
