import { describe, expect, it } from "vitest";
import { ksTwoSample, normalCdf, ols, predictiveInterval, tost, wilcoxonGreater } from "./stats.ts";

// Expected values below are worked by hand from the textbook formulas (no implementation consulted).

describe("normalCdf", () => {
  it("matches standard normal table values", () => {
    expect(normalCdf(0)).toBeCloseTo(0.5, 7);
    expect(normalCdf(1)).toBeCloseTo(0.8413447, 6);
    expect(normalCdf(1.96)).toBeCloseTo(0.9750021, 6);
    expect(normalCdf(-1.96)).toBeCloseTo(0.0249979, 6);
  });
});

describe("wilcoxonGreater", () => {
  it("drops zeros, averages tied ranks, and applies tie and continuity corrections", () => {
    // d = x - y = [6, -2, 2, 0, 4, 4, -1]; the zero is dropped, so n = 6.
    // |d| ranks: 1 -> 1; 2, 2 -> 2.5, 2.5; 4, 4 -> 4.5, 4.5; 6 -> 6. W+ = 6 + 2.5 + 4.5 + 4.5 = 17.5.
    // mean = 6*7/4 = 10.5; var = 6*7*13/24 - (2^3-2 + 2^3-2)/48 = 22.75 - 0.25 = 22.5.
    // z = (17.5 - 10.5 - 0.5) / sqrt(22.5) = 1.37032; p = 1 - Phi(z) = 0.0853.
    const y = [0, 0, 0, 5, 0, 0, 0];
    const x = [6, -2, 2, 5, 4, 4, -1];
    const r = wilcoxonGreater(x, y);
    expect(r.n).toBe(6);
    expect(r.w).toBeCloseTo(17.5, 9);
    expect(r.z).toBeCloseTo(1.37032, 4);
    expect(r.p).toBeCloseTo(0.0853, 3);
  });

  it("with every difference zero has n = 0 and p = 1", () => {
    const r = wilcoxonGreater([1, 2, 3], [1, 2, 3]);
    expect(r.n).toBe(0);
    expect(r.p).toBe(1);
  });

  it("gives p above 0.5 when x is below y", () => {
    expect(wilcoxonGreater([1, 2, 3, 4, 5], [6, 7, 8, 9, 10]).p).toBeGreaterThan(0.5);
  });
});

describe("tost", () => {
  it("identical samples with a wide margin give a small p", () => {
    // a = b = 1..5: diff 0, variance 2.5 each, se = sqrt(2.5/5 + 2.5/5) = 1; margin 3 -> z = 3, p = 1 - Phi(3) = 0.00135.
    const r = tost([1, 2, 3, 4, 5], [1, 2, 3, 4, 5], 3);
    expect(r.diff).toBe(0);
    expect(r.p).toBeCloseTo(0.0013499, 6);
  });

  it("p is the larger of the two one-sided p-values", () => {
    // a mean 14, b mean 15: diff = -1; each variance 10, se = sqrt(2 + 2) = 2; margin 4.
    // lower test z = (-1 + 4)/2 = 1.5, p = 0.0668072; upper test z = (4 + 1)/2 = 2.5, p = 0.0062097.
    const r = tost([10, 12, 14, 16, 18], [11, 13, 15, 17, 19], 4);
    expect(r.diff).toBeCloseTo(-1, 9);
    expect(r.p).toBeCloseTo(0.0668072, 6);
  });

  it("a difference beyond the margin is not equivalent (p above 0.5)", () => {
    expect(tost([10, 11, 12, 13, 14], [1, 2, 3, 4, 5], 1).p).toBeGreaterThan(0.5);
  });
});

describe("ksTwoSample", () => {
  it("identical samples have d = 0 and p = 1", () => {
    const r = ksTwoSample([1, 2, 3, 4], [1, 2, 3, 4]);
    expect(r.d).toBe(0);
    expect(r.p).toBeCloseTo(1, 9);
  });

  it("fully separated samples have d = 1 and the plain asymptotic p", () => {
    // n = m = 3: lambda = d * sqrt(nm/(n+m)) = sqrt(1.5); p = 2 * sum (-1)^(k-1) exp(-2 k^2 lambda^2)
    // = 2 * (e^-3 - e^-12 + ...) = 0.09956 (no small-sample correction).
    const r = ksTwoSample([1, 2, 3], [4, 5, 6]);
    expect(r.d).toBe(1);
    expect(r.p).toBeCloseTo(0.09956, 4);
  });
});

describe("predictiveInterval", () => {
  it("is deterministic for a seed and ordered", () => {
    const values = [3, 7, 1, 9, 4, 6];
    const a = predictiveInterval(values, 6, 1000, 0.95, 42);
    expect(predictiveInterval(values, 6, 1000, 0.95, 42)).toEqual(a);
    expect(a[0]).toBeLessThanOrEqual(a[1]);
    expect(a[0]).toBeGreaterThanOrEqual(1);
    expect(a[1]).toBeLessThanOrEqual(9);
  });

  it("is symmetric: reflecting the values reflects the interval (lower = sorted[floor(tail*draws)], upper = sorted[draws - 1 - floor(tail*draws)])", () => {
    // Same seed, same indices drawn: the means of the negated values are the negated means, so their sorted
    // order is reversed. With draws = 10,000 and level 0.999 the tail is 5 draws, so the interval must be
    // sorted[5] and sorted[9994]; a rule that takes sorted[9995] above breaks the reflection.
    const values = Array.from({ length: 100_000 }, (_, i) => i + i * i * 1e-7);
    const [lo, hi] = predictiveInterval(values, 1, 10_000, 0.999, 1);
    const [rlo, rhi] = predictiveInterval(values.map((v) => -v), 1, 10_000, 0.999, 1);
    expect(rlo).toBeCloseTo(-hi, 9);
    expect(rhi).toBeCloseTo(-lo, 9);
  });

  it("collapses to the value when every value is equal", () => {
    expect(predictiveInterval([5, 5, 5], 4, 500, 0.9, 1)).toEqual([5, 5]);
  });

  it("with n = 1 spans the extremes: single draws from {0, 10} are 0 or 10", () => {
    expect(predictiveInterval([0, 10], 1, 2000, 0.9, 7)).toEqual([0, 10]);
  });

  it("for the mean of 100 draws from {0, 10} lies near 5 +/- 1.96 * 0.5", () => {
    // Each mean has expectation 5 and sd 10 * 0.5 / sqrt(100) = 0.5; central 95% is about [4.02, 5.98].
    const [lo, hi] = predictiveInterval([0, 10], 100, 10000, 0.95, 3);
    expect(lo).toBeGreaterThan(3.8);
    expect(lo).toBeLessThan(4.3);
    expect(hi).toBeGreaterThan(5.7);
    expect(hi).toBeLessThan(6.2);
  });
});

describe("ols", () => {
  it("fits the textbook example x = 1..5, y = 2 4 5 4 5", () => {
    // Sxx = 10, Sxy = 6 -> slope 0.6; SST = 6, SSE = 2.4 -> r2 = 0.6; s^2 = 2.4/3 = 0.8; se = sqrt(0.8/10) = 0.282843.
    const r = ols([1, 2, 3, 4, 5], [2, 4, 5, 4, 5]);
    expect(r.slope).toBeCloseTo(0.6, 9);
    expect(r.se).toBeCloseTo(0.282843, 5);
    expect(r.r2).toBeCloseTo(0.6, 9);
  });

  it("a perfect line has r2 = 1 and se = 0", () => {
    const r = ols([1, 2, 3, 4], [3, 5, 7, 9]);
    expect(r.slope).toBeCloseTo(2, 9);
    expect(r.r2).toBeCloseTo(1, 9);
    expect(r.se).toBeCloseTo(0, 9);
  });
});
