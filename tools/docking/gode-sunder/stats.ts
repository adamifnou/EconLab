// Statistics for the Gode-Sunder comparison: pure functions, no dependencies.

const sum = (v: number[]): number => v.reduce((a, b) => a + b, 0);
const mean = (v: number[]): number => sum(v) / v.length;
const variance = (v: number[]): number => {
  const m = mean(v);
  return sum(v.map((x) => (x - m) ** 2)) / (v.length - 1);
};

/** Standard normal CDF by its Taylor series, exact to double precision for |x| <= 8. */
export function normalCdf(x: number): number {
  if (x < -8) return 0;
  if (x > 8) return 1;
  let term = x;
  let total = x;
  for (let n = 1; n < 300; n++) {
    term *= (x * x) / (2 * n + 1);
    total += term;
  }
  return 0.5 + (total * Math.exp((-x * x) / 2)) / Math.sqrt(2 * Math.PI);
}

/** One-sided Wilcoxon signed-rank test that x exceeds y: zeros dropped, tie and continuity corrections. */
export function wilcoxonGreater(x: number[], y: number[]): { n: number; w: number; z: number; p: number } {
  const d = x.map((v, i) => v - y[i]).filter((v) => v !== 0);
  const n = d.length;
  if (n === 0) return { n, w: 0, z: 0, p: 1 };
  const sorted = d.map(Math.abs).sort((a, b) => a - b);
  // Average rank (1-based) of each absolute value, and the tie groups' sizes.
  const rank = new Map<number, number>();
  let ties = 0;
  for (let i = 0; i < n; ) {
    let j = i;
    while (j < n && sorted[j] === sorted[i]) j++;
    rank.set(sorted[i], (i + 1 + j) / 2);
    ties += (j - i) ** 3 - (j - i);
    i = j;
  }
  const w = sum(d.filter((v) => v > 0).map((v) => rank.get(Math.abs(v))!));
  const variance = (n * (n + 1) * (2 * n + 1)) / 24 - ties / 48;
  const z = (w - (n * (n + 1)) / 4 - 0.5) / Math.sqrt(variance);
  return { n, w, z, p: 1 - normalCdf(z) };
}

/** Two one-sided tests that the mean difference a - b lies within +/- margin (normal, Welch standard error). */
export function tost(a: number[], b: number[], margin: number): { diff: number; p: number } {
  const diff = mean(a) - mean(b);
  const se = Math.sqrt(variance(a) / a.length + variance(b) / b.length);
  const p = Math.max(1 - normalCdf((diff + margin) / se), 1 - normalCdf((margin - diff) / se));
  return { diff, p };
}

/** Two-sample Kolmogorov-Smirnov statistic and its plain asymptotic p-value. */
export function ksTwoSample(a: number[], b: number[]): { d: number; p: number } {
  const below = (v: number[], t: number): number => v.filter((x) => x <= t).length / v.length;
  const d = Math.max(...[...a, ...b].map((t) => Math.abs(below(a, t) - below(b, t))));
  const lambda = d * Math.sqrt((a.length * b.length) / (a.length + b.length));
  // The series converges slowly below this, where p is above 0.99999.
  if (lambda < 0.2) return { d, p: 1 };
  let p = 0;
  for (let k = 1; k <= 100; k++) p += 2 * (-1) ** (k - 1) * Math.exp(-2 * k * k * lambda * lambda);
  return { d, p: Math.min(1, Math.max(0, p)) };
}

/** Central `level` interval of the mean of `n` draws with replacement from `values`, by simulation. */
export function predictiveInterval(
  values: number[],
  n: number,
  draws: number,
  level: number,
  seed: number,
): [number, number] {
  // mulberry32
  let state = seed >>> 0;
  const random = (): number => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const means = Array.from({ length: draws }, () => {
    let total = 0;
    for (let i = 0; i < n; i++) total += values[Math.floor(random() * values.length)];
    return total / n;
  }).sort((p, q) => p - q);
  const tail = (1 - level) / 2;
  return [means[Math.floor(tail * draws)], means[Math.min(draws - 1, Math.floor((1 - tail) * draws))]];
}

/** Least-squares line of y on x: slope, its standard error and r squared. */
export function ols(x: number[], y: number[]): { slope: number; se: number; r2: number } {
  const [mx, my] = [mean(x), mean(y)];
  const sxx = sum(x.map((v) => (v - mx) ** 2));
  const slope = sum(x.map((v, i) => (v - mx) * (y[i] - my))) / sxx;
  const sse = sum(x.map((v, i) => (y[i] - my - slope * (v - mx)) ** 2));
  const sst = sum(y.map((v) => (v - my) ** 2));
  return { slope, se: Math.sqrt(sse / (x.length - 2) / sxx), r2: 1 - sse / sst };
}
