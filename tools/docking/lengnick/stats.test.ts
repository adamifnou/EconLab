import { describe, expect, it } from "vitest";
import { G1Accumulator, g1, medianInBand, percentile, ranks, spearman } from "./stats.ts";

// Hand-worked: [1, 2, 3, 10] has n = 4, mean = 16 / 4 = 4, deviations -3, -2, -1, 6.
//   m2 = (9 + 4 + 1 + 36) / 4 = 50 / 4 = 12.5
//   m3 = (-27 - 8 - 1 + 216) / 4 = 180 / 4 = 45
//   g1 = m3 / m2^1.5 = 45 / (12.5 * sqrt(12.5)) = 45 / 44.19417... = 1.01823...
const G1_OF_1_2_3_10 = 45 / (12.5 * Math.sqrt(12.5));

describe("g1", () => {
  it("is the third population moment over the second to the power 1.5", () => {
    expect(G1_OF_1_2_3_10).toBeCloseTo(1.01823, 5);
    expect(g1([1, 2, 3, 10])).toBeCloseTo(G1_OF_1_2_3_10, 12);
  });

  it("does not depend on the order, and is 0 for a symmetric sample, negative for a left tail", () => {
    expect(g1([10, 3, 1, 2])).toBeCloseTo(G1_OF_1_2_3_10, 12);
    expect(g1([1, 2, 3])).toBe(0); // deviations -1, 0, 1: m3 = 0
    expect(g1([-1, -2, -3, -10])).toBeCloseTo(-G1_OF_1_2_3_10, 12); // mirror image
  });
});

describe("percentile (nearest rank)", () => {
  // 20 values, 1..20 in a scrambled order; the sorted k-th value is k.
  const twenty = [7, 19, 3, 12, 1, 20, 14, 5, 9, 16, 2, 11, 18, 4, 8, 15, 6, 13, 10, 17];

  it("is sorted[ceil(p/100 * n) - 1]: p = 95 of 20 takes rank 19, p = 100 the maximum", () => {
    expect(percentile(twenty, 95)).toBe(19); // ceil(0.95 * 20) = 19
    expect(percentile(twenty, 100)).toBe(20); // rank 20
    expect(percentile(twenty, 50)).toBe(10); // ceil(10) = 10
    expect(percentile(twenty, 5)).toBe(1); // ceil(1) = 1
    expect(percentile(twenty, 96)).toBe(20); // ceil(19.2) = 20
  });

  it("rounds a fractional rank up: n = 4, p = 25 is rank 1, p = 26 is rank 2", () => {
    expect(percentile([10, 1, 3, 2], 25)).toBe(1); // ceil(1) = 1
    expect(percentile([10, 1, 3, 2], 26)).toBe(2); // ceil(1.04) = 2
  });

  it("does not change its input and refuses p outside (0, 100]", () => {
    const input = [3, 1, 2];
    percentile(input, 50);
    expect(input).toEqual([3, 1, 2]);
    expect(() => percentile(twenty, 0)).toThrow();
    expect(() => percentile(twenty, 100.5)).toThrow();
  });
});

describe("medianInBand", () => {
  // 100 values, 1..100 scrambled by a stride of 37 (coprime to 100); the 42nd..59th sorted are 42..59.
  const hundred = Array.from({ length: 100 }, (_, i) => ((i * 37) % 100) + 1);

  it("passes when the 42nd to 59th sorted values all lie in [lo, hi]", () => {
    expect([...hundred].sort((a, b) => a - b)[41]).toBe(42);
    expect(medianInBand(hundred, 42, 59)).toBe(true);
    expect(medianInBand(hundred, 0, 1000)).toBe(true);
  });

  it("fails when the 42nd is below lo or the 59th above hi", () => {
    expect(medianInBand(hundred, 43, 59)).toBe(false); // 42nd value is 42 < 43
    expect(medianInBand(hundred, 42, 58)).toBe(false); // 59th value is 59 > 58
  });

  it("needs exactly 100 values", () => {
    expect(() => medianInBand(hundred.slice(1), 0, 1000)).toThrow();
    expect(() => medianInBand([...hundred, 101], 0, 1000)).toThrow();
  });
});

describe("G1Accumulator", () => {
  it("equals g1 on the same integers, added one at a time", () => {
    const acc = new G1Accumulator();
    for (const x of [1, 2, 3, 10]) acc.add(x);
    expect(acc.g1()).toBeCloseTo(G1_OF_1_2_3_10, 12);
  });

  it("is exact for large values: g1 does not change when every value shifts by 1e9", () => {
    // Shifting leaves every deviation alone, so g1 of [1e9+1, 1e9+2, 1e9+3, 1e9+10] is that of [1, 2, 3, 10].
    // Float power sums reach 1e27 here and lose the deviations of size 1 entirely.
    const acc = new G1Accumulator();
    for (const x of [1_000_000_001, 1_000_000_002, 1_000_000_003, 1_000_000_010]) acc.add(x);
    expect(acc.g1()).toBeCloseTo(G1_OF_1_2_3_10, 12);
  });

  it("takes whole numbers as BigInt too, and many repeats", () => {
    const acc = new G1Accumulator();
    for (let i = 0; i < 1_000; i++) for (const x of [1n, 2n, 3n, 10n]) acc.add(x + 5_000_000_000n);
    expect(acc.g1()).toBeCloseTo(G1_OF_1_2_3_10, 12); // each value 1000 times: same moments
  });
});

describe("ranks (average rank, 1-based)", () => {
  it("gives the position in sorted order, in the input's order", () => {
    expect(ranks([10, 30, 20])).toEqual([1, 3, 2]);
  });

  it("gives tied values the mean of the positions they share", () => {
    // sorted 1, 2, 3, 3: the two 3s sit at positions 3 and 4, so each gets (3 + 4) / 2 = 3.5
    expect(ranks([3, 1, 3, 2])).toEqual([3.5, 1, 3.5, 2]);
    expect(ranks([5, 5, 5])).toEqual([2, 2, 2]); // positions 1..3, mean 2
  });

  it("does not change its input", () => {
    const input = [3, 1, 2];
    ranks(input);
    expect(input).toEqual([3, 1, 2]);
  });
});

describe("spearman", () => {
  it("without ties is 1 - 6 sum(d^2) / (n (n^2 - 1))", () => {
    // x = 1..5 and y = [2, 1, 4, 3, 5] are their own ranks: d = -1, 1, -1, 1, 0, sum d^2 = 4,
    // rho = 1 - 6 * 4 / (5 * 24) = 1 - 0.2 = 0.8
    expect(spearman([1, 2, 3, 4, 5], [2, 1, 4, 3, 5])).toBeCloseTo(0.8, 12);
  });

  it("with ties is Pearson on the average ranks", () => {
    // x = [1, 2, 2, 3] has ranks [1, 2.5, 2.5, 4]; y = [1, 3, 2, 4] has ranks [1, 3, 2, 4]; both means 2.5.
    // dx = [-1.5, 0, 0, 1.5], dy = [-1.5, 0.5, -0.5, 1.5]: sum dx dy = 2.25 + 2.25 = 4.5,
    // sum dx^2 = 4.5, sum dy^2 = 2.25 + 0.25 + 0.25 + 2.25 = 5, rho = 4.5 / sqrt(4.5 * 5) = sqrt(0.9) = 0.94868...
    expect(spearman([1, 2, 2, 3], [1, 3, 2, 4])).toBeCloseTo(Math.sqrt(0.9), 12);
  });

  it("is -1 for a perfectly reversed order, whatever the spacing", () => {
    expect(spearman([1, 2, 3, 4], [40, 30, 20, 10])).toBeCloseTo(-1, 12);
    expect(spearman([1, 2, 3, 4], [1000, 9, 8, 7])).toBeCloseTo(-1, 12); // ranks 4, 3, 2, 1 against 1..4
  });

  it("refuses samples of different length", () => {
    expect(() => spearman([1, 2, 3], [1, 2])).toThrow();
  });
});
