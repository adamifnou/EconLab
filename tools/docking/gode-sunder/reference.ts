// Clean-room reference for the Gode and Sunder (1993) docking protocol
// (docs/docking/gode-sunder-1993.md). Integers only, no dependencies.

export type Schedule = { buyers: number[][]; sellers: number[][] };
export type Trade = { buyer: number; seller: number; price: number; value: number; cost: number };
export type Period = { trades: Trade[]; capped: boolean };
export type Rule = "zi_c" | "zi_u";

const six = (units: number[]): number[][] => Array.from({ length: 6 }, () => units.slice());
const rep = (v: number, n: number): number[] => Array(n).fill(v);

export const SCHEDULES: Record<number, Schedule> = {
  1: { buyers: six([102, 97, 92, 87, 82, 77]), sellers: six([34, 46, 58, 70, 82, 94]) },
  2: { buyers: six([117, 105, 93, 81, 69, 57]), sellers: six([49, 54, 59, 64, 69, 74]) },
  3: { buyers: six([133, 95, 90]), sellers: six([90, 95, 100]) },
  4: { buyers: six([180, 175, 170, 164, 159]), sellers: six([90, 140, 170, 190, 197]) },
  5: {
    buyers: [
      [160, 154, 148, 142, 136, 130],
      [158, 152, 146, 140, 134, 128],
      [156, 150, 144, 138, 132],
      rep(126, 7),
      rep(126, 6),
      rep(126, 6),
    ],
    sellers: [
      [96, 102, 108, 114, 120, 126],
      [98, 104, 110, 116, 122, 128],
      [100, 106, 112, 118, 124],
      rep(130, 7),
      rep(130, 6),
      rep(130, 6),
    ],
  },
};

const LOW = 1;
const HIGH = 200;
const DEFAULT_CAP = 100_000;

// xoshiro128** seeded through splitmix32.
function makeRng(seed: number): () => number {
  let x = seed >>> 0;
  const split = () => {
    x = (x + 0x9e3779b9) >>> 0;
    let z = x;
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
    return (z ^ (z >>> 16)) >>> 0;
  };
  const s = [split(), split(), split(), split()];
  const rotl = (v: number, k: number) => ((v << k) | (v >>> (32 - k))) >>> 0;
  return () => {
    const r = Math.imul(rotl(Math.imul(s[1], 5) >>> 0, 7), 9) >>> 0;
    const t = (s[1] << 9) >>> 0;
    s[2] ^= s[0];
    s[3] ^= s[1];
    s[1] ^= s[2];
    s[0] ^= s[3];
    s[2] ^= t;
    s[3] = rotl(s[3], 11);
    s[0] >>>= 0;
    s[1] >>>= 0;
    s[2] >>>= 0;
    s[3] >>>= 0;
    return r;
  };
}

// Uniform integer in 0..n-1 by rejection (no modulo bias).
function below(next: () => number, n: number): number {
  const limit = 4294967296 - (4294967296 % n);
  let r = next();
  while (r >= limit) r = next();
  return r % n;
}

export function simulate(opts: {
  market: number;
  rule: Rule;
  periods: number;
  seed: number;
  cap?: number;
}): Period[] {
  const sched = SCHEDULES[opts.market];
  if (!sched) throw new Error(`unknown market ${opts.market}`);
  const cap = opts.cap ?? DEFAULT_CAP;
  const next = makeRng(opts.seed);
  const out: Period[] = [];
  for (let p = 0; p < opts.periods; p++) out.push(period(sched, opts.rule, cap, next));
  return out;
}

function period(sched: Schedule, rule: Rule, cap: number, next: () => number): Period {
  const bi = Array(6).fill(0); // next unit index per buyer
  const si = Array(6).fill(0);
  let bid: { who: number; price: number } | null = null;
  let ask: { who: number; price: number } | null = null;
  const trades: Trade[] = [];
  let submissions = 0;

  for (;;) {
    const buyers = [...Array(6).keys()].filter((i) => bi[i] < sched.buyers[i].length);
    const sellers = [...Array(6).keys()].filter((i) => si[i] < sched.sellers[i].length);
    if (buyers.length === 0 || sellers.length === 0) break;
    if (rule === "zi_c") {
      const best = Math.max(...buyers.map((i) => sched.buyers[i][bi[i]]));
      const cheap = Math.min(...sellers.map((i) => sched.sellers[i][si[i]]));
      if (best < cheap) break;
    }
    if (submissions >= cap) return { trades, capped: true };
    submissions++;

    // One trader, uniform among those with units left (A4).
    const k = below(next, buyers.length + sellers.length);
    if (k < buyers.length) {
      const who = buyers[k];
      const value = sched.buyers[who][bi[who]];
      const hi = rule === "zi_c" ? value : HIGH;
      const price = LOW + below(next, hi - LOW + 1);
      if (ask && price >= ask.price) {
        trades.push({
          buyer: who,
          seller: ask.who,
          price: ask.price,
          value,
          cost: sched.sellers[ask.who][si[ask.who]],
        });
        bi[who]++;
        si[ask.who]++;
        bid = null;
        ask = null;
      } else if (!bid || price > bid.price) {
        bid = { who, price };
      }
    } else {
      const who = sellers[k - buyers.length];
      const cost = sched.sellers[who][si[who]];
      const lo = rule === "zi_c" ? cost : LOW;
      const price = lo + below(next, HIGH - lo + 1);
      if (bid && price <= bid.price) {
        trades.push({
          buyer: bid.who,
          seller: who,
          price: bid.price,
          value: sched.buyers[bid.who][bi[bid.who]],
          cost,
        });
        bi[bid.who]++;
        si[who]++;
        bid = null;
        ask = null;
      } else if (!ask || price < ask.price) {
        ask = { who, price };
      }
    }
  }
  return { trades, capped: false };
}
