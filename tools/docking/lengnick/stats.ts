// Statistics of the Lengnick (2013) docking comparison: protocol §6.3 and the 2026-12-29 second amendment.
// Floats only for derived statistics (ADR 0013); integer inputs stay exact until the last division.

/** Exact streaming g1 = m3 / m2^1.5 of integers, from BigInt power sums n, Σx, Σx², Σx³. */
export class G1Accumulator {
  private n = 0n;
  private s1 = 0n;
  private s2 = 0n;
  private s3 = 0n;

  add(x: number | bigint): void {
    const v = BigInt(x); // throws on a non-integer
    this.n += 1n;
    this.s1 += v;
    this.s2 += v * v;
    this.s3 += v * v * v;
  }

  /** With B = n·Σx² − (Σx)² and A = n²·Σx³ − 3n·ΣxΣx² + 2(Σx)³: m2 = B/n², m3 = A/n³, so g1 = A / B^1.5. */
  g1(): number {
    const { n, s1, s2, s3 } = this;
    const b = Number(n * s2 - s1 * s1);
    const a = Number(n * n * s3 - 3n * n * s1 * s2 + 2n * s1 ** 3n);
    return a / (b * Math.sqrt(b));
  }
}

/** g1 of the values: exact for integers, a two-pass float population g1 (m3 / m2^1.5 about the mean) otherwise. */
export function g1(values: Iterable<number | bigint>): number {
  const xs = [...values];
  if (xs.every((x) => typeof x === "bigint" || Number.isInteger(x))) {
    const acc = new G1Accumulator();
    for (const x of xs) acc.add(x);
    return acc.g1();
  }
  const f = xs.map(Number);
  const m = mean(f);
  const m2 = mean(f.map((x) => (x - m) ** 2));
  const m3 = mean(f.map((x) => (x - m) ** 3));
  return m3 / m2 ** 1.5;
}

/** Nearest rank: the ceil(p/100 · n)-th smallest value, p in (0, 100]. */
export function percentile(values: readonly number[], p: number): number {
  if (!(p > 0 && p <= 100)) throw new Error(`percentile ${p} is outside (0, 100]`);
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.ceil((p * sorted.length) / 100) - 1];
}

export const mean = (v: readonly number[]) => v.reduce((s, a) => s + a, 0) / v.length;

/** The usual median: the middle value, or the average of the middle two. (Not nearest rank: that is percentile(values, 50).) */
export function median(values: readonly number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const m = sorted.length >> 1;
  return sorted.length % 2 ? sorted[m] : (sorted[m - 1] + sorted[m]) / 2;
}

/** The 42nd and 59th smallest of exactly 100 values: the ends of the middle band. */
export function middleBand(values: readonly number[]): { low: number; high: number } {
  if (values.length !== 100) throw new Error(`medianInBand needs 100 values, got ${values.length}`);
  const sorted = [...values].sort((a, b) => a - b);
  return { low: sorted[41], high: sorted[58] };
}

/** The 42nd to 59th smallest of exactly 100 values all lie in [lo, hi]. */
export function medianInBand(values: readonly number[], lo: number, hi: number): boolean {
  const { low, high } = middleBand(values);
  return low >= lo && high <= hi;
}

/** Average ranks, 1-based, in input order: a tie of t values at positions i..i+t-1 takes their mean. */
export function ranks(values: readonly number[]): number[] {
  if (values.some(Number.isNaN)) throw new Error("ranks: input contains NaN");
  const order = values.map((_, i) => i).sort((a, b) => values[a] - values[b]);
  const out = new Array<number>(values.length);
  for (let i = 0; i < order.length; ) {
    let j = i;
    while (j + 1 < order.length && values[order[j + 1]] === values[order[i]]) j++;
    for (let k = i; k <= j; k++) out[order[k]] = (i + j) / 2 + 1;
    i = j + 1;
  }
  return out;
}

/** Spearman rho: Pearson correlation of the average ranks. */
export function spearman(x: readonly number[], y: readonly number[]): number {
  if (x.length !== y.length) throw new Error(`spearman needs equal lengths, got ${x.length} and ${y.length}`);
  const rx = ranks(x);
  const ry = ranks(y);
  const mx = mean(rx);
  const my = mean(ry);
  let sxy = 0, sxx = 0, syy = 0;
  for (let i = 0; i < rx.length; i++) {
    sxy += (rx[i] - mx) * (ry[i] - my);
    sxx += (rx[i] - mx) ** 2;
    syy += (ry[i] - my) ** 2;
  }
  return sxy / Math.sqrt(sxx * syy);
}

/** erfc to about 1e-15 relative: a positive-term series below x = 2 (no cancellation), a continued fraction above. */
function erfc(x: number): number {
  if (x < 0) return 2 - erfc(-x);
  if (x < 2) {
    let term = x;
    let sum = x;
    for (let n = 1; n < 200; n++) {
      term *= (2 * x * x) / (2 * n + 1);
      sum += term;
    }
    return 1 - (2 / Math.sqrt(Math.PI)) * Math.exp(-x * x) * sum;
  }
  let tail = x; // erfc = e^{-x²}/√π / (x + (1/2)/(x + 1/(x + (3/2)/(x + ...))))
  for (let k = 120; k >= 1; k--) tail = x + k / 2 / tail;
  return Math.exp(-x * x) / Math.sqrt(Math.PI) / tail;
}

/** 2 (1 - Phi(|z|)). */
export function twoSidedNormalP(z: number): number {
  return erfc(Math.abs(z) / Math.SQRT2);
}

/** Mann-Whitney U of x against y (U counts x above y), z by the normal approximation with the tie-corrected variance, no continuity correction. */
export function mannWhitney(x: readonly number[], y: readonly number[], alpha: number): { U: number; z: number; p: number; reject: boolean } {
  const n1 = x.length;
  const n2 = y.length;
  const N = n1 + n2;
  const all = [...x, ...y];
  const r = ranks(all);
  const R1 = r.slice(0, n1).reduce((s, a) => s + a, 0);
  const U = R1 - (n1 * (n1 + 1)) / 2;
  const counts = new Map<number, number>();
  for (const v of all) counts.set(v, (counts.get(v) ?? 0) + 1);
  let ties = 0;
  for (const t of counts.values()) ties += t ** 3 - t;
  const variance = ((n1 * n2) / 12) * (N + 1 - ties / (N * (N - 1)));
  const z = (U - (n1 * n2) / 2) / Math.sqrt(variance);
  const p = twoSidedNormalP(z);
  return { U, z, p, reject: p < alpha };
}

/** Hodges-Lehmann shift of x over y (median of all x_i - y_j) with Moses' interval at z, and the shift over median(y). */
export function hodgesLehmann(x: readonly number[], y: readonly number[], z = 2.5758293035489): { shift: number; lower: number; upper: number; relative: number | null } {
  const n = x.length * y.length;
  const diffs = x.flatMap((a) => y.map((b) => a - b)).sort((a, b) => a - b);
  const c = Math.max(1, Math.floor(n / 2 - z * Math.sqrt((n * (x.length + y.length + 1)) / 12)));
  const shift = median(diffs);
  return { shift, lower: diffs[c - 1], upper: diffs[n - c], relative: median(y) === 0 ? null : shift / median(y) };
}

/** Vargha-Delaney A = P(x > y) + P(x = y)/2, with the unpooled Brunner-Munzel interval A +- z sigma clipped to [0, 1]. */
export function varghaDelaney(x: readonly number[], y: readonly number[], z = 2.5758293035489): { A: number; lower: number; upper: number } {
  const n1 = x.length;
  const n2 = y.length;
  const overall = ranks([...x, ...y]);
  // S_k^2 = sum (R - R_within - mean(R) + (n_k + 1)/2)^2 / (n_k - 1)
  const s2 = (own: number[], within: number[]) => {
    const m = mean(own);
    const half = (own.length + 1) / 2;
    return own.reduce((s, r, i) => s + (r - within[i] - m + half) ** 2, 0) / (own.length - 1);
  };
  const r1 = overall.slice(0, n1);
  const r2 = overall.slice(n1);
  const A = (mean(r1) - (n1 + 1) / 2) / n2;
  const sigma = Math.sqrt(s2(r1, ranks(x)) / (n1 * n2 * n2) + s2(r2, ranks(y)) / (n2 * n1 * n1));
  return { A, lower: Math.max(0, A - z * sigma), upper: Math.min(1, A + z * sigma) };
}

/** ln Gamma(x), x > 0 (Lanczos, g = 7, about 1e-15 relative). */
function lnGamma(x: number): number {
  const c = [0.99999999999980993, 676.5203681218851, -1259.1392167224028, 771.32342877765313, -176.61502916214059, 12.507343278686905, -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7];
  if (x < 0.5) return Math.log(Math.PI / Math.sin(Math.PI * x)) - lnGamma(1 - x);
  const t = x - 1 + 7.5;
  let a = c[0];
  for (let i = 1; i < 9; i++) a += c[i] / (x - 1 + i);
  return 0.5 * Math.log(2 * Math.PI) + (x - 0.5) * Math.log(t) - t + Math.log(a);
}

/** Regularised incomplete beta I_x(a, b), by Lentz's continued fraction. */
export function regularizedBeta(x: number, a: number, b: number): number {
  if (x <= 0) return 0;
  if (x >= 1) return 1;
  if (x > (a + 1) / (a + b + 2)) return 1 - regularizedBeta(1 - x, b, a);
  const tiny = 1e-300;
  let c = 1;
  let d = 1 - ((a + b) * x) / (a + 1);
  d = 1 / (Math.abs(d) < tiny ? tiny : d);
  let f = d;
  for (let m = 1; m <= 1000; m++) {
    for (const num of [(m * (b - m) * x) / ((a + 2 * m - 1) * (a + 2 * m)), (-(a + m) * (a + b + m) * x) / ((a + 2 * m) * (a + 2 * m + 1))]) {
      d = 1 + num * d;
      d = 1 / (Math.abs(d) < tiny ? tiny : d);
      c = 1 + num / c;
      if (Math.abs(c) < tiny) c = tiny;
      f *= c * d;
    }
    if (Math.abs(c * d - 1) < 1e-16) break;
  }
  return (Math.exp(a * Math.log(x) + b * Math.log(1 - x) + lnGamma(a + b) - lnGamma(a) - lnGamma(b)) * f) / a;
}

export function studentTCdf(t: number, df: number): number {
  const tail = 0.5 * regularizedBeta(df / (df + t * t), df / 2, 0.5);
  return t > 0 ? 1 - tail : tail;
}

/** The t with studentTCdf(t, df) = p, by bisection on a bracket that doubles until it holds p. */
export function studentTQuantile(p: number, df: number): number {
  if (!(p > 0 && p < 1)) throw new Error(`quantile level ${p} is outside (0, 1)`);
  if (p === 0.5) return 0;
  if (p < 0.5) return -studentTQuantile(1 - p, df);
  let lo = 0;
  let hi = 1;
  while (studentTCdf(hi, df) < p) hi *= 2;
  for (let i = 0; i < 200; i++) {
    const mid = (lo + hi) / 2;
    if (studentTCdf(mid, df) < p) lo = mid;
    else hi = mid;
  }
  return (lo + hi) / 2;
}

const sampleVar = (v: readonly number[]) => {
  const m = mean(v);
  return v.reduce((s, a) => s + (a - m) ** 2, 0) / (v.length - 1);
};

/** Welch's t, one-sided (H1: mean x > mean y), Welch-Satterthwaite df. */
export function welchT(x: readonly number[], y: readonly number[]): { t: number; df: number; p: number } {
  const a = sampleVar(x) / x.length;
  const b = sampleVar(y) / y.length;
  const t = (mean(x) - mean(y)) / Math.sqrt(a + b);
  const df = (a + b) ** 2 / (a ** 2 / (x.length - 1) + b ** 2 / (y.length - 1));
  return { t, df, p: 1 - studentTCdf(t, df) };
}

/** Paired t on the differences d, one-sided (H1: mean d > 0), df n - 1. */
export function pairedT(d: readonly number[]): { mean: number; t: number; df: number; p: number } {
  const m = mean(d);
  const df = d.length - 1;
  const t = m / Math.sqrt(sampleVar(d) / d.length);
  return { mean: m, t, df, p: 1 - studentTCdf(t, df) };
}

/** Least-squares line of y on x, with the slope's two-sided interval at `level` from t((1 + level)/2; n - 2). */
export function olsSlope(x: readonly number[], y: readonly number[], level = 0.99): { slope: number; intercept: number; se: number; lower: number; upper: number } {
  if (x.length !== y.length) throw new Error(`olsSlope needs equal lengths, got ${x.length} and ${y.length}`);
  const n = x.length;
  const mx = mean(x);
  const my = mean(y);
  let sxx = 0, sxy = 0;
  for (let i = 0; i < n; i++) {
    sxx += (x[i] - mx) ** 2;
    sxy += (x[i] - mx) * (y[i] - my);
  }
  const slope = sxy / sxx;
  const intercept = my - slope * mx;
  const sse = y.reduce((s, v, i) => s + (v - intercept - slope * x[i]) ** 2, 0);
  const se = Math.sqrt(sse / (n - 2) / sxx);
  const half = studentTQuantile((1 + level) / 2, n - 2) * se;
  return { slope, intercept, se, lower: slope - half, upper: slope + half };
}

/** The x in (0, 1) with I_x(a, b) = p, by bisection. */
function betaQuantile(p: number, a: number, b: number): number {
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 200; i++) {
    const mid = (lo + hi) / 2;
    if (regularizedBeta(mid, a, b) < p) lo = mid;
    else hi = mid;
  }
  return (lo + hi) / 2;
}

/** Clopper-Pearson exact two-sided interval for k successes in n trials. */
export function clopperPearson(k: number, n: number, level = 0.95): { lower: number; upper: number } {
  if (!Number.isInteger(k) || !Number.isInteger(n) || k < 0 || k > n) throw new Error(`clopperPearson needs integers with 0 <= k <= n, got k = ${k}, n = ${n}`);
  const alpha = 1 - level;
  return {
    lower: k === 0 ? 0 : betaQuantile(alpha / 2, k, n - k + 1),
    upper: k === n ? 1 : betaQuantile(1 - alpha / 2, k + 1, n - k),
  };
}

/** Period T / j* of the largest periodogram power over j = jMin..jMax, of the series minus its mean. */
export function cycleLength(series: readonly number[], jMin = 5, jMax = 500): number {
  const T = series.length;
  const m = mean(series);
  const x = series.map((v) => v - m);
  // The angle 2π·(j t mod T)/T keeps every table lookup exact for integer j and t.
  const cos = Array.from({ length: T }, (_, k) => Math.cos((2 * Math.PI * k) / T));
  const sin = Array.from({ length: T }, (_, k) => Math.sin((2 * Math.PI * k) / T));
  let best = -1;
  let bestJ = jMin;
  for (let j = jMin; j <= jMax; j++) {
    let re = 0, im = 0;
    for (let t = 0; t < T; t++) {
      const k = (j * t) % T;
      re += x[t] * cos[k];
      im -= x[t] * sin[k];
    }
    const power = re * re + im * im;
    // Powers within a relative 1e-9 are a tie (the smaller j keeps it); this tolerance only absorbs float rounding.
    if (power > best * (1 + 1e-9)) {
      best = power;
      bestJ = j;
    }
  }
  return T / bestJ;
}

/** Hodrick-Prescott cycle y - tau, tau solving (I + lambda K'K) tau = y (K the second differences), by a banded LDL' in O(n). */
export function hpCycle(series: readonly number[], lambda: number): number[] {
  const n = series.length;
  // Lower bands of the symmetric pentadiagonal A: diag[i] = A[i][i], b1[i] = A[i][i-1], b2[i] = A[i][i-2].
  const diag = new Array<number>(n).fill(1);
  const b1 = new Array<number>(n).fill(0);
  const b2 = new Array<number>(n).fill(0);
  for (let i = 0; i + 2 < n; i++) {
    // Row i of K is (1, -2, 1) at columns i..i+2; add lambda times its outer product.
    diag[i] += lambda;
    diag[i + 1] += 4 * lambda;
    diag[i + 2] += lambda;
    b1[i + 1] -= 2 * lambda;
    b1[i + 2] -= 2 * lambda;
    b2[i + 2] += lambda;
  }
  const d = new Array<number>(n).fill(0);
  const l1 = new Array<number>(n).fill(0); // L[i][i-1]
  const l2 = new Array<number>(n).fill(0); // L[i][i-2]
  for (let i = 0; i < n; i++) {
    if (i >= 2) l2[i] = b2[i] / d[i - 2];
    if (i >= 1) l1[i] = (b1[i] - (i >= 2 ? l2[i] * l1[i - 1] * d[i - 2] : 0)) / d[i - 1];
    d[i] = diag[i] - (i >= 1 ? l1[i] ** 2 * d[i - 1] : 0) - (i >= 2 ? l2[i] ** 2 * d[i - 2] : 0);
  }
  const z = new Array<number>(n);
  for (let i = 0; i < n; i++) z[i] = series[i] - (i >= 1 ? l1[i] * z[i - 1] : 0) - (i >= 2 ? l2[i] * z[i - 2] : 0);
  const tau = new Array<number>(n);
  for (let i = n - 1; i >= 0; i--) tau[i] = z[i] / d[i] - (i + 1 < n ? l1[i + 1] * tau[i + 1] : 0) - (i + 2 < n ? l2[i + 2] * tau[i + 2] : 0);
  return series.map((v, i) => v - tau[i]);
}

/** r(k) = Pearson corr(y_t, p_{t+k}) over the n - |k| overlapping pairs, for k = -maxLag..maxLag (index k + maxLag). */
export function crossCorrelogram(y: readonly number[], p: readonly number[], maxLag = 8): number[] {
  return Array.from({ length: 2 * maxLag + 1 }, (_, i) => {
    const k = i - maxLag;
    const a = k >= 0 ? y.slice(0, y.length - k) : y.slice(-k);
    const b = k >= 0 ? p.slice(k) : p.slice(0, p.length + k);
    const ma = mean(a);
    const mb = mean(b);
    let sab = 0, saa = 0, sbb = 0;
    for (let t = 0; t < a.length; t++) {
      sab += (a[t] - ma) * (b[t] - mb);
      saa += (a[t] - ma) ** 2;
      sbb += (b[t] - mb) ** 2;
    }
    return sab / Math.sqrt(saa * sbb);
  });
}
