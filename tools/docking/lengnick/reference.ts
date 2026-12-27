// Clean-room reference for the Lengnick (2013) docking protocol
// (docs/docking/lengnick-2013.md). No dependencies. Money is in nanos,
// goods in milli-goods, prices in nanos per milli-good.

export type Rng = {
  next(): number;
  below(n: number): number;
  between(lo: number, hi: number): number;
  shuffle<T>(items: readonly T[]): T[];
};

export type Household = { money: number; omega: number; employer: number; sellers: number[] };
export type Firm = {
  money: number;
  inventory: number;
  price: number;
  wage: number;
  dOld: number;
  workers: number[];
};
export type World = { households: Household[]; firms: Firm[] };
export type Params = { H: number; F: number; links: number };

export const DEFAULTS: Params = { H: 1000, F: 100, links: 7 };

const UNIT = 1_000_000_000;
const TWO32 = 4294967296;

// splitmix32 step, used to seed and to hash the stream name.
function mix(x: number): number {
  let z = (x + 0x9e3779b9) >>> 0;
  z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
  z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
  return (z ^ (z >>> 16)) >>> 0;
}

// xoshiro128** seeded from the seed and a named stream.
export function makeRng(seed: number, stream = ""): Rng {
  let h = mix(seed >>> 0) ^ mix(Math.floor(seed / TWO32) + 1);
  for (let i = 0; i < stream.length; i++) h = mix(h ^ stream.charCodeAt(i));
  const s: number[] = [];
  for (let i = 0; i < 4; i++) {
    h = mix(h + i);
    s.push(h);
  }
  const rotl = (v: number, k: number) => ((v << k) | (v >>> (32 - k))) >>> 0;
  const next = (): number => {
    const r = Math.imul(rotl(Math.imul(s[1], 5) >>> 0, 7), 9) >>> 0;
    const t = (s[1] << 9) >>> 0;
    s[2] ^= s[0];
    s[3] ^= s[1];
    s[1] ^= s[2];
    s[0] ^= s[3];
    s[2] ^= t;
    s[3] = rotl(s[3], 11);
    for (let i = 0; i < 4; i++) s[i] >>>= 0;
    return r;
  };
  // Uniform integer in 0..n-1 by rejection on 53 random bits (no modulo bias).
  const below = (n: number): number => {
    if (!Number.isInteger(n) || n < 1 || n > 2 ** 53) throw new Error(`below(${n})`);
    const limit = 2 ** 53 - (2 ** 53 % n);
    for (;;) {
      const r = (next() >>> 11) * TWO32 + next();
      if (r < limit) return r % n;
    }
  };
  const between = (lo: number, hi: number): number => lo + below(hi - lo + 1);
  const shuffle = <T>(items: readonly T[]): T[] => {
    const a = items.slice();
    for (let i = a.length - 1; i > 0; i--) {
      const j = below(i + 1);
      [a[i], a[j]] = [a[j], a[i]];
    }
    return a;
  };
  return { next, below, between, shuffle };
}

export function totalMoney(w: World): number {
  return w.households.reduce((a, h) => a + h.money, 0) + w.firms.reduce((a, f) => a + f.money, 0);
}

// Protocol section 6.1. Both starts are drawn per seed from the stream "init".
export function initialWorld(opts: {
  start: "ic1" | "ic2";
  seed: number;
  params?: Partial<Params>;
}): World {
  const { H, F, links } = { ...DEFAULTS, ...opts.params };
  const ic2 = opts.start === "ic2";
  const rng = makeRng(opts.seed, "init");
  // A value times a multiplier drawn uniformly from [lo, hi] ppm, on a 1e-6 grid.
  const scaled = (v: number, lo: number, hi: number) =>
    Math.floor((v * rng.between(lo, hi)) / 1_000_000);

  const households: Household[] = Array.from({ length: H }, () => ({
    money: ic2 ? rng.between(50 * UNIT, 150 * UNIT) : 100 * UNIT,
    omega: ic2 ? scaled(60 * UNIT, 800_000, 1_200_000) : 60 * UNIT,
    employer: -1,
    sellers: [],
  }));

  const wages = Array.from({ length: F }, () =>
    ic2 ? scaled(60 * UNIT, 800_000, 1_200_000) : 60 * UNIT,
  );
  const workers: number[][] = Array.from({ length: F }, () => []);
  const order = rng.shuffle(Array.from({ length: H }, (_, i) => i));
  const jobless = ic2 ? Math.round(H / 10) : 0;
  order.slice(jobless).forEach((h, k) => {
    workers[k % F].push(h);
    households[h].employer = k % F;
  });

  const firms: Firm[] = wages.map((wage, i) => {
    const l = workers[i].length;
    // Price per milli-good: 1.05 x wage / 63,000 = wage x 21 / (20 x 63,000).
    const implied = Math.floor((wage * 21) / (20 * 63_000));
    return {
      money: Math.floor((wage * l) / 10),
      inventory: 36_000 * l,
      price: ic2 ? scaled(implied, 900_000, 1_100_000) : implied,
      wage,
      dOld: 60_000 * l,
      workers: workers[i],
    };
  });

  const k = Math.min(links, F);
  const ids = Array.from({ length: F }, (_, i) => i);
  for (const h of households) h.sellers = rng.shuffle(ids).slice(0, k);
  return { households, firms };
}
