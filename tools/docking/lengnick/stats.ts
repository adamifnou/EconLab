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

export function g1(values: Iterable<number | bigint>): number {
  const acc = new G1Accumulator();
  for (const x of values) acc.add(x);
  return acc.g1();
}

/** Nearest rank: the ceil(p/100 · n)-th smallest value, p in (0, 100]. */
export function percentile(values: readonly number[], p: number): number {
  if (!(p > 0 && p <= 100)) throw new Error(`percentile ${p} is outside (0, 100]`);
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.ceil((p * sorted.length) / 100) - 1];
}

/** The 42nd to 59th smallest of exactly 100 values all lie in [lo, hi]. */
export function medianInBand(values: readonly number[], lo: number, hi: number): boolean {
  if (values.length !== 100) throw new Error(`medianInBand needs 100 values, got ${values.length}`);
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[41] >= lo && sorted[58] <= hi;
}

/** Average ranks, 1-based, in input order: a tie of t values at positions i..i+t-1 takes their mean. */
export function ranks(values: readonly number[]): number[] {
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
  const mean = (v: number[]) => v.reduce((s, a) => s + a, 0) / v.length;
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

const median = (sorted: readonly number[]) => {
  const m = sorted.length >> 1;
  return sorted.length % 2 ? sorted[m] : (sorted[m - 1] + sorted[m]) / 2;
};

/** Hodges-Lehmann shift of x over y (median of all x_i - y_j) with Moses' interval at z, and the shift over median(y). */
export function hodgesLehmann(x: readonly number[], y: readonly number[], z = 2.5758293035489): { shift: number; lower: number; upper: number; relative: number } {
  const n = x.length * y.length;
  const diffs = x.flatMap((a) => y.map((b) => a - b)).sort((a, b) => a - b);
  const c = Math.max(1, Math.floor(n / 2 - z * Math.sqrt((n * (x.length + y.length + 1)) / 12)));
  const shift = median(diffs);
  return { shift, lower: diffs[c - 1], upper: diffs[n - c], relative: shift / median([...y].sort((a, b) => a - b)) };
}

/** Vargha-Delaney A = P(x > y) + P(x = y)/2, with the unpooled Brunner-Munzel interval A +- z sigma clipped to [0, 1]. */
export function varghaDelaney(x: readonly number[], y: readonly number[], z = 2.5758293035489): { A: number; lower: number; upper: number } {
  const n1 = x.length;
  const n2 = y.length;
  const overall = ranks([...x, ...y]);
  const mean = (v: number[]) => v.reduce((s, a) => s + a, 0) / v.length;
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
