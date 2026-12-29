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
