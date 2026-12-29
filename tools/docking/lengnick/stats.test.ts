import { describe, expect, it } from "vitest";
import { G1Accumulator, g1, medianInBand, percentile, ranks, spearman, mannWhitney, twoSidedNormalP, hodgesLehmann, varghaDelaney, studentTCdf, studentTQuantile, welchT, pairedT, olsSlope, clopperPearson, cycleLength, hpCycle, crossCorrelogram } from "./stats.ts";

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

describe("twoSidedNormalP", () => {
  it("is 2 (1 - Phi(|z|)): about 0.01 at z = 2.5758, 1 at 0, symmetric", () => {
    expect(twoSidedNormalP(2.5758)).toBeCloseTo(0.01, 4); // 2 * 0.0049996 = 0.0100008
    expect(twoSidedNormalP(0)).toBeCloseTo(1, 12);
    expect(twoSidedNormalP(-1.96)).toBeCloseTo(0.05, 3); // 0.04999579
  });
});

describe("mannWhitney (two-sided, normal approximation, ties corrected, no continuity correction)", () => {
  it("without ties: x = [1, 3, 5], y = [2, 4, 6, 8]", () => {
    // n1 = 3, n2 = 4, N = 7. Ranks of x: 1, 3, 5, so R1 = 9 and U = 9 - 3 * 4 / 2 = 3.
    // Mean n1 n2 / 2 = 6. Variance n1 n2 / 12 * (N + 1) = 12 / 12 * 8 = 8, sigma = 2.82843.
    // z = (3 - 6) / 2.82843 = -1.06066, p = 2 Phi(-1.06066) = 0.28884.
    const r = mannWhitney([1, 3, 5], [2, 4, 6, 8], 0.05);
    expect(r.U).toBe(3);
    expect(r.z).toBeCloseTo(-1.06066, 4);
    expect(r.p).toBeCloseTo(0.28884, 4);
    expect(r.reject).toBe(false);
    expect(mannWhitney([1, 3, 5], [2, 4, 6, 8], 0.3).reject).toBe(true); // p < alpha
  });

  it("with ties: x = [1, 2, 2], y = [2, 3, 4, 5]", () => {
    // N = 7. Sorted 1, 2, 2, 2, 3, 4, 5: the three 2s share positions 2..4, average rank 3.
    // Ranks of x: 1, 3, 3, so R1 = 7 and U = 7 - 6 = 1. Mean 6.
    // Tie term sum(t^3 - t) = 27 - 3 = 24, over N (N - 1) = 42 is 0.571429.
    // Variance 12 / 12 * (8 - 0.571429) = 7.428571, sigma = 2.725541.
    // z = (1 - 6) / 2.725541 = -1.834498, p = 2 Phi(-1.834498) = 0.066580.
    const r = mannWhitney([1, 2, 2], [2, 3, 4, 5], 0.1);
    expect(r.U).toBe(1);
    expect(r.z).toBeCloseTo(-1.834498, 4);
    expect(r.p).toBeCloseTo(0.06658, 4);
    expect(r.reject).toBe(true); // 0.0666 < 0.1
    expect(mannWhitney([1, 2, 2], [2, 3, 4, 5], 0.05).reject).toBe(false);
  });

  it("is the mirror image when the samples swap: U' = n1 n2 - U, z' = -z, same p", () => {
    const a = mannWhitney([1, 3, 5], [2, 4, 6, 8], 0.05);
    const b = mannWhitney([2, 4, 6, 8], [1, 3, 5], 0.05);
    expect(b.U).toBe(12 - a.U);
    expect(b.z).toBeCloseTo(-a.z, 12);
    expect(b.p).toBeCloseTo(a.p, 12);
  });
});

describe("hodgesLehmann (shift of x over y, Moses interval)", () => {
  it("n = 10 each, C = 15: x = 11..20, y = 1..10", () => {
    // Differences x_i - y_j = 10 + d with d = i - j in -9..9, value 10 + d occurring 10 - |d| times.
    // Counts from the bottom: d = -9: 1, -8: 2, -7: 3, -6: 4, -5: 5, so 1, 3, 6, 10, 15 differences lie at or below d = -5.
    // C = floor(100 / 2 - 2.5758293 * sqrt(100 * 21 / 12)) = floor(50 - 2.5758293 * 13.228757) = floor(15.92) = 15.
    // The 15th smallest is 10 - 5 = 5 (lower); the (101 - 15) = 86th smallest is the 15th largest, 10 + 5 = 15 (upper).
    // The 100 differences are symmetric about 10, so the median (mean of the 50th and 51st) is 10.
    // median(y) = (5 + 6) / 2 = 5.5, so the shift relative to it is 10 / 5.5.
    const x = Array.from({ length: 10 }, (_, i) => 11 + i);
    const y = Array.from({ length: 10 }, (_, j) => 1 + j);
    const r = hodgesLehmann(x, y);
    expect(r.shift).toBe(10);
    expect(r.lower).toBe(5);
    expect(r.upper).toBe(15);
    expect(r.relative).toBeCloseTo(10 / 5.5, 12);
  });

  it("takes z from the third argument: z = 1 on the same data gives C = floor(50 - 13.228757) = 36", () => {
    // d = -5 held cumulative 15; d = -4: 6 more (21), -3: 7 (28), -2: 8 (36), so the 36th smallest is 10 - 2 = 8;
    // the 65th smallest (101 - 36) is the 36th largest, 10 + 2 = 12.
    const x = Array.from({ length: 10 }, (_, i) => 11 + i);
    const y = Array.from({ length: 10 }, (_, j) => 1 + j);
    const r = hodgesLehmann(x, y, 1);
    expect([r.lower, r.upper]).toEqual([8, 12]);
  });

  it("clamps C to 1 in a small sample: the interval is the smallest and the largest difference", () => {
    // x = [4, 5, 6], y = [1, 2, 3]: n1 n2 = 9, N = 6; C = floor(4.5 - 2.5758 * sqrt(9 * 7 / 12)) = floor(4.5 - 5.90) = -2, so 1.
    // Differences, sorted: 1, 2, 2, 3, 3, 3, 4, 4, 5. Lower = 1st = 1, upper = (9 + 1 - 1) = 9th = 5.
    // Median = 5th = 3; median(y) = 2, so the relative shift is 1.5.
    const r = hodgesLehmann([4, 5, 6], [1, 2, 3]);
    expect(r).toEqual({ shift: 3, lower: 1, upper: 5, relative: 1.5 });
  });

  it("takes the mean of the two middle differences when their count is even", () => {
    // x = [1, 5], y = [0, 2]: differences 1, -1, 5, 3, sorted -1, 1, 3, 5, median (1 + 3) / 2 = 2; median(y) = 1.
    const r = hodgesLehmann([1, 5], [0, 2]);
    expect(r.shift).toBe(2);
    expect(r.relative).toBe(2);
    expect([r.lower, r.upper]).toEqual([-1, 5]); // C clamps to 1
  });

  it("does not change its inputs", () => {
    const x = [5, 1], y = [2, 0];
    hodgesLehmann(x, y);
    expect([x, y]).toEqual([[5, 1], [2, 0]]);
  });
});

describe("varghaDelaney (A = P(x > y) + P(x = y) / 2, Brunner-Munzel interval)", () => {
  // x = [1, 2, 2], y = [2, 3, 4, 5]; n1 = 3, n2 = 4, N = 7.
  // Overall ranks (the three 2s share positions 2..4, average 3): x -> 1, 3, 3 and y -> 3, 5, 6, 7.
  // R1 = 7, A = (7 / 3 - 4 / 2) / 4 = (1 / 3) / 4 = 1 / 12, the same as U / (n1 n2) = 1 / 12 (mannWhitney: U = 1).
  // Ranks within each sample: x -> 1, 2.5, 2.5 and y -> 1, 2, 3, 4.
  // Sample 1: mean overall rank 7 / 3, (n1 + 1) / 2 = 2. Terms R - R(k) - mean + 2:
  //   1 - 1 - 7/3 + 2 = -1/3;  3 - 2.5 - 7/3 + 2 = 1/6;  1/6.  Squares 1/9 + 1/36 + 1/36 = 1/6, S1^2 = (1/6) / 2 = 1/12.
  // Sample 2: mean overall rank 21 / 4 = 5.25, (n2 + 1) / 2 = 2.5. Terms:
  //   3 - 1 - 5.25 + 2.5 = -0.75;  5 - 2 - 5.25 + 2.5 = 0.25;  0.25;  0.25.  Squares 0.5625 + 3 * 0.0625 = 0.75, S2^2 = 0.75 / 3 = 0.25.
  // sigma^2 = (1/12) / (3 * 16) + 0.25 / (4 * 9) = 1/576 + 4/576 = 5/576, sigma = sqrt(5) / 24 = 0.0931695.
  const x = [1, 2, 2], y = [2, 3, 4, 5];

  it("A is U / (n1 n2) and the interval is A +- z sigma", () => {
    const r = varghaDelaney(x, y, 0.5); // z = 0.5: 1/12 -+ 0.0465847, inside [0, 1]
    expect(r.A).toBeCloseTo(1 / 12, 12);
    expect(mannWhitney(x, y, 0.05).U / (3 * 4)).toBeCloseTo(r.A, 12);
    expect(r.lower).toBeCloseTo(0.0367486, 6);
    expect(r.upper).toBeCloseTo(0.1299181, 6);
  });

  it("clips the interval to [0, 1] at the default z", () => {
    // z = 2.5758293: 1/12 - 0.2399888 = -0.1567 -> 0, and 1/12 + 0.2399888 = 0.3233221.
    const r = varghaDelaney(x, y);
    expect(r.lower).toBe(0);
    expect(r.upper).toBeCloseTo(0.3233221, 6);
    // Swapped, A = 11/12 and the upper end 0.9167 + 0.24 clips to 1; the lower end is 11/12 - 0.2399888 = 0.6766779.
    const s = varghaDelaney(y, x);
    expect(s.A).toBeCloseTo(11 / 12, 12);
    expect(s.upper).toBe(1);
    expect(s.lower).toBeCloseTo(0.6766779, 6);
  });

  it("fully separated samples have A = 1 or 0 and sigma = 0, so the interval is a point", () => {
    // x = [5, 6, 7] over y = [1, 2, 3]: x ranks 4, 5, 6 against within-sample 1, 2, 3 and mean 5, (n+1)/2 = 2:
    // every term is R - R(k) - mean + 2 = 0 (4-1-5+2, 5-2-5+2, 6-3-5+2); y likewise (1-1-2+2, ...) = 0. So sigma = 0.
    expect(varghaDelaney([5, 6, 7], [1, 2, 3])).toEqual({ A: 1, lower: 1, upper: 1 });
    expect(varghaDelaney([1, 2, 3], [5, 6, 7])).toEqual({ A: 0, lower: 0, upper: 0 });
  });

  it("does not change its inputs", () => {
    const a = [3, 1], b = [2, 0];
    varghaDelaney(a, b);
    expect([a, b]).toEqual([[3, 1], [2, 0]]);
  });
});

// References for the Student t block: quantiles at df 48, 19, 1 and 3 are the standard table values
// (2.682204, 2.539483, 12.7062, 5.840909, 3.182446). scipy is not installed here, so every other
// reference number (df 7.5, the p-values) comes from a separate Python check: Simpson's rule, 200,000
// steps, on the t density written with math.lgamma, which reproduces those table values to 6 places.
describe("student t", () => {
  it("quantiles match the tables", () => {
    expect(studentTQuantile(0.995, 48)).toBeCloseTo(2.682204, 5);
    expect(studentTQuantile(0.99, 19)).toBeCloseTo(2.539483, 5);
    expect(studentTQuantile(0.975, 1)).toBeCloseTo(12.7062, 4);
    expect(studentTQuantile(0.995, 3)).toBeCloseTo(5.840909, 5);
  });

  it("takes a real df: t(0.975; 7.5) = 2.333040", () => {
    expect(studentTQuantile(0.975, 7.5)).toBeCloseTo(2.33304, 5);
    expect(studentTCdf(1, 7.5)).toBeCloseTo(0.825762, 6);
    expect(studentTCdf(2, 7.5)).toBeCloseTo(0.958552, 6);
  });

  it("has the closed forms at df 1 and 2, is 0.5 at 0, and is symmetric", () => {
    expect(studentTCdf(0, 5)).toBeCloseTo(0.5, 12);
    expect(studentTCdf(1, 1)).toBeCloseTo(0.5 + Math.atan(1) / Math.PI, 10); // Cauchy: 0.75
    expect(studentTCdf(1, 2)).toBeCloseTo(0.5 + 1 / (2 * Math.sqrt(3)), 10); // 0.788675
    expect(studentTCdf(-2, 7.5)).toBeCloseTo(1 - 0.958552, 6);
  });

  it("quantile inverts the CDF", () => {
    expect(studentTCdf(studentTQuantile(0.9, 12.3), 12.3)).toBeCloseTo(0.9, 10);
    expect(studentTQuantile(0.5, 9)).toBeCloseTo(0, 10);
  });
});

describe("welchT (one-sided, H1: mean x > mean y)", () => {
  it("x = [2, 4, 6, 8], y = [1, 2, 3]", () => {
    // mean x = 5, var x = (9 + 1 + 1 + 9) / 3 = 20/3, /n1 = 5/3;  mean y = 2, var y = (1 + 0 + 1) / 2 = 1, /n2 = 1/3.
    // se^2 = 5/3 + 1/3 = 2, t = 3 / sqrt(2) = 2.121320.
    // df = 2^2 / ((5/3)^2 / 3 + (1/3)^2 / 2) = 4 / (0.925926 + 0.055556) = 4.075472.
    // p = 1 - CDF(2.121320; 4.075472) = 0.049956 (Python numeric integral).
    const r = welchT([2, 4, 6, 8], [1, 2, 3]);
    expect(r.t).toBeCloseTo(2.12132, 5);
    expect(r.df).toBeCloseTo(4.075472, 5);
    expect(r.p).toBeCloseTo(0.049956, 5);
  });

  it("is one-sided: swapping the samples gives 1 - p", () => {
    expect(welchT([1, 2, 3], [2, 4, 6, 8]).p).toBeCloseTo(1 - 0.049956, 5);
  });
});

describe("pairedT (one-sided, H1: mean d > 0)", () => {
  it("d = [1, 2, 3, 4, 0]", () => {
    // mean 2; deviations -1, 0, 1, 2, -2, sum of squares 10, var = 10 / 4 = 2.5, se = sqrt(2.5 / 5) = 0.707107.
    // t = 2 / 0.707107 = 2.828427, df = 4, p = 1 - CDF(2.828427; 4) = 0.023710 (Python numeric integral).
    const r = pairedT([1, 2, 3, 4, 0]);
    expect(r.mean).toBe(2);
    expect(r.t).toBeCloseTo(2.828427, 5);
    expect(r.df).toBe(4);
    expect(r.p).toBeCloseTo(0.02371, 5);
  });

  it("a negative mean gives p above 0.5", () => {
    expect(pairedT([-1, -2, -3, -4, 0]).p).toBeCloseTo(1 - 0.02371, 5);
  });
});

describe("olsSlope", () => {
  it("x = 1..5, y = [2, 4, 5, 4, 6]", () => {
    // mean x = 3, mean y = 4.2. Sxx = 10, Sxy = 4.4 + 0.2 + 0 - 0.2 + 3.6 = 8, slope 0.8, intercept 4.2 - 2.4 = 1.8.
    // Fitted 2.6, 3.4, 4.2, 5.0, 5.8; residuals -0.6, 0.6, 0.8, -1, 0.2; SSE = 0.36 + 0.36 + 0.64 + 1 + 0.04 = 2.4.
    // s^2 = 2.4 / 3 = 0.8, se = sqrt(0.8 / 10) = 0.282843. t(0.995; 3) = 5.840909: 0.8 -+ 1.652059 = [-0.852059, 2.452059].
    const r = olsSlope([1, 2, 3, 4, 5], [2, 4, 5, 4, 6]);
    expect(r.slope).toBeCloseTo(0.8, 12);
    expect(r.intercept).toBeCloseTo(1.8, 12);
    expect(r.se).toBeCloseTo(0.282843, 6);
    expect(r.lower).toBeCloseTo(-0.852059, 5);
    expect(r.upper).toBeCloseTo(2.452059, 5);
  });

  it("level 0.95 uses t(0.975; 3) = 3.182446: 0.8 -+ 0.900132", () => {
    const r = olsSlope([1, 2, 3, 4, 5], [2, 4, 5, 4, 6], 0.95);
    expect(r.lower).toBeCloseTo(-0.100132, 5);
    expect(r.upper).toBeCloseTo(1.700132, 5);
  });

  it("refuses unequal lengths", () => {
    expect(() => olsSlope([1, 2, 3], [1, 2])).toThrow();
  });
});

// Clopper-Pearson references: k = 5, n = 10 at 95% is the textbook [0.1871, 0.8129]. The other numbers come from
// a separate Python check that bisects the binomial definition itself (lower: P(X >= k | p) = alpha / 2,
// upper: P(X <= k | p) = alpha / 2), so they do not use the Beta quantile the code is meant to use.
describe("clopperPearson (exact two-sided interval)", () => {
  it("k = 5, n = 10: [0.187086, 0.812914]", () => {
    const r = clopperPearson(5, 10);
    expect(r.lower).toBeCloseTo(0.187086, 5);
    expect(r.upper).toBeCloseTo(0.812914, 5);
  });

  it("k = 95, n = 100: [0.887165, 0.983568]", () => {
    const r = clopperPearson(95, 100);
    expect(r.lower).toBeCloseTo(0.887165, 5);
    expect(r.upper).toBeCloseTo(0.983568, 5);
  });

  it("k = 0 has lower 0 and upper 1 - (alpha / 2)^(1 / n); k = n has upper 1 and lower (alpha / 2)^(1 / n)", () => {
    // n = 20, alpha / 2 = 0.025: 0.025^(1/20) = 0.831567, so upper = 0.168433 for k = 0 and lower = 0.831567 for k = n.
    const zero = clopperPearson(0, 20);
    expect(zero.lower).toBe(0);
    expect(zero.upper).toBeCloseTo(1 - 0.025 ** (1 / 20), 10);
    expect(zero.upper).toBeCloseTo(0.168433, 6);
    const all = clopperPearson(20, 20);
    expect(all.upper).toBe(1);
    expect(all.lower).toBeCloseTo(0.025 ** (1 / 20), 10);
  });

  it("takes the level: k = 3, n = 10 at 99% is [0.037007, 0.735114]", () => {
    const r = clopperPearson(3, 10, 0.99);
    expect(r.lower).toBeCloseTo(0.037007, 5);
    expect(r.upper).toBeCloseTo(0.735114, 5);
  });

  it("refuses k outside 0..n", () => {
    expect(() => clopperPearson(-1, 10)).toThrow(/k/);
    expect(() => clopperPearson(11, 10)).toThrow(/k/);
  });
});

// Cycle length (protocol amendment 2026-12-29, section 7.1): period T / j* where j* maximises the periodogram
// I(j) = |sum_t (x_t - mean) e^(-2 pi i j t / T)|^2 over j = jMin..jMax. A cosine with a whole number j of cycles
// in the T observations puts all its power at j (I(j) = (amplitude T / 2)^2) and none elsewhere.
describe("cycleLength", () => {
  const wave = (T: number, parts: [number, number][], level = 0, phase = 0) =>
    Array.from({ length: T }, (_, t) => level + parts.reduce((s, [a, j]) => s + a * Math.cos((2 * Math.PI * j * t) / T + phase), 0));

  it("a pure cosine of period 100 over T = 6,000 (j = 60) has length 100", () => {
    expect(cycleLength(wave(6000, [[1, 60]], 0, 0.7))).toBeCloseTo(100, 9); // 6000 / 60
  });

  it("with two cosines the larger amplitude wins: T = 240, j = 10 (period 24) against j = 24 (period 10)", () => {
    expect(cycleLength(wave(240, [[1, 10], [0.5, 24]]), 1, 120)).toBeCloseTo(24, 9); // I(10) = 120^2, I(24) = 60^2
    expect(cycleLength(wave(240, [[0.5, 10], [1, 24]]), 1, 120)).toBeCloseTo(10, 9);
  });

  it("an exact tie takes the smaller j, the longer period: equal amplitudes at j = 10 and j = 20 give 240 / 10 = 24", () => {
    // The two powers agree to rounding error, so the test holds an implementation to treating them as equal.
    expect(cycleLength(wave(240, [[1, 10], [1, 20]]), 1, 120)).toBeCloseTo(24, 9);
  });

  it("removes the mean first: 100 + cos at j = 12 over T = 240 searched from j = 0 gives 20, not the constant", () => {
    // Without mean removal I(0) = (100 * 240)^2 would win. With it I(0) = 0 and I(12) = 120^2.
    expect(cycleLength(wave(240, [[1, 12]], 100), 0, 120)).toBeCloseTo(20, 9);
  });

  it("looks only at jMin..jMax: the defaults are 5 and 500", () => {
    // Over T = 6,000 a cosine at j = 3 (amplitude 2) is below the default jMin = 5 and one at j = 600 is above jMax = 500.
    expect(cycleLength(wave(6000, [[2, 3], [1, 60]]))).toBeCloseTo(100, 9);
    expect(cycleLength(wave(6000, [[2, 600], [1, 60]]))).toBeCloseTo(100, 9);
    expect(cycleLength(wave(6000, [[2, 3], [1, 60]]), 1, 500)).toBeCloseTo(2000, 9); // allowed: 6000 / 3
  });
});

describe("hpCycle (Hodrick-Prescott cycle y - tau, tau solves (I + lambda K'K) tau = y)", () => {
  const near = (got: number[], want: number[], digits = 10) => {
    expect(got.length).toBe(want.length);
    want.forEach((w, i) => expect(got[i]).toBeCloseTo(w, digits));
  };

  it("a straight line has no cycle, for any lambda; lambda = 0 leaves no cycle either", () => {
    near(hpCycle([3, 5, 7, 9, 11], 1_600), [0, 0, 0, 0, 0]);
    near(hpCycle([3, 5, 7, 9, 11], 1), [0, 0, 0, 0, 0]);
    near(hpCycle([1, 0, 4, 2, 9], 0), [0, 0, 0, 0, 0]); // tau = y
  });

  it("n = 4, lambda = 1, y = [1, 0, 0, 1], by hand", () => {
    // K = [[1, -2, 1, 0], [0, 1, -2, 1]], K'K = [[1, -2, 1, 0], [-2, 5, -4, 1], [1, -4, 5, -2], [0, 1, -2, 1]].
    // I + K'K = [[2, -2, 1, 0], [-2, 6, -4, 1], [1, -4, 6, -2], [0, 1, -2, 2]]. y is symmetric, so tau = [a, b, b, a]:
    //   row 1: 2a - 2b + b = 1;  row 2: -2a + 6b - 4b + a = -a + 2b = 0, so a = 2b and 3b = 1: b = 1/3, a = 2/3.
    // Check: row 3 = 2/3 - 4/3 + 2 - 4/3 = 0 = y_3, row 4 = 1/3 - 2/3 + 4/3 = 1 = y_4 (the system holds on every row).
    // tau = [2/3, 1/3, 1/3, 2/3], cycle = y - tau = [1/3, -1/3, -1/3, 1/3].
    near(hpCycle([1, 0, 0, 1], 1), [1 / 3, -1 / 3, -1 / 3, 1 / 3]);
  });

  it("a huge lambda forces tau to the least-squares line: y = [1, 0, 0, 1] has line 0.5, so cycle [0.5, -0.5, -0.5, 0.5]", () => {
    near(hpCycle([1, 0, 0, 1], 1e8), [0.5, -0.5, -0.5, 0.5], 4);
  });

  it("does not change its input", () => {
    const y = [1, 0, 0, 1];
    hpCycle(y, 1);
    expect(y).toEqual([1, 0, 0, 1]);
  });
});

describe("crossCorrelogram (r(k) = corr(y_t, p_{t+k}) over the n - |k| overlapping pairs)", () => {
  // y = [1, 3, 2, 5, 4, 6], p = [9, 0, 1, 3, 2, 5]; p_{t+2} = y_t for t = 0..3. maxLag = 3, so entries k = -3..3 (index k + 3).
  const y = [1, 3, 2, 5, 4, 6], p = [9, 0, 1, 3, 2, 5];
  const r = () => crossCorrelogram(y, p, 3);

  it("has 2 maxLag + 1 entries, one per lag from -maxLag to maxLag", () => {
    expect(r().length).toBe(7);
  });

  it("k = 2: p is y shifted by two, so the correlation is exactly 1", () => {
    // pairs (y_t, p_{t+2}), t = 0..3: (1, 1), (3, 3), (2, 2), (5, 5)
    expect(r()[3 + 2]).toBeCloseTo(1, 12);
  });

  it("k = 1 (positive lag, p after y): pairs t = 0..4, y = [1, 3, 2, 5, 4] (mean 3), p = [0, 1, 3, 2, 5] (mean 2.2)", () => {
    // dy = [-2, 0, -1, 2, 1], dp = [-2.2, -1.2, 0.8, -0.2, 2.8]: sum dy dp = 4.4 + 0 - 0.8 - 0.4 + 2.8 = 6, sum dy^2 = 10, sum dp^2 = 14.8.
    expect(r()[3 + 1]).toBeCloseTo(6 / Math.sqrt(10 * 14.8), 12); // 0.493197
  });

  it("k = -1 (negative lag, p before y): pairs (y_t, p_{t-1}), t = 1..5, y = [3, 2, 5, 4, 6] (mean 4), p = [9, 0, 1, 3, 2] (mean 3)", () => {
    // dy = [-1, -2, 1, 0, 2], dp = [6, -3, -2, 0, -1]: sum dy dp = -6 + 6 - 2 + 0 - 2 = -4, sum dy^2 = 10, sum dp^2 = 50.
    expect(r()[3 - 1]).toBeCloseTo(-4 / Math.sqrt(10 * 50), 12); // -0.178885
  });

  it("k = 0 uses all six pairs with their own means: y mean 3.5, p mean 10 / 3", () => {
    // sum dy dp = -6, sum dy^2 = 17.5, sum dp^2 = 160 / 3.
    expect(r()[3]).toBeCloseTo(-6 / Math.sqrt(17.5 * (160 / 3)), 12); // -0.196396
  });

  it("defaults to maxLag 8", () => {
    expect(crossCorrelogram(Array.from({ length: 20 }, (_, i) => i * i), Array.from({ length: 20 }, (_, i) => i)).length).toBe(17);
  });
});

// Review R5: a NaN must stop the run, not pass through ranks as a silent wrong answer.
describe("NaN and zero references fail loudly", () => {
  it("ranks, spearman and mannWhitney throw on NaN", () => {
    expect(() => ranks([1, Number.NaN, 3])).toThrow(/NaN/);
    expect(() => spearman([1, 2, Number.NaN], [1, 2, 3])).toThrow(/NaN/);
    expect(() => mannWhitney([1, 2, Number.NaN], [4, 5, 6], 0.01)).toThrow(/NaN/);
  });

  it("hodgesLehmann gives a null relative shift when the reference median is 0", () => {
    const r = hodgesLehmann([1, 2, 3, 4], [0, 0, 0, 0]);
    expect(r.shift).toBeCloseTo(2.5, 12); // differences 1..4, each four times
    expect(r.relative).toBeNull();
  });
});
