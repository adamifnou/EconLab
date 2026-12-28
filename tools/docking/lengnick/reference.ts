// Clean-room reference for the Lengnick (2013) docking protocol
// (docs/docking/lengnick-2013.md). No dependencies. Money is in nanos,
// goods in milli-goods, prices in nanos per milli-good.

export type Rng = {
  next(): number;
  below(n: number): number;
  between(lo: number, hi: number): number;
  shuffle<T>(items: readonly T[]): T[];
};

export type Household = {
  money: number;
  omega: number;
  employer: number;
  sellers: number[];
  shortfalls: Record<number, number>; // N14: firm -> requested minus supplied this month
  plan: number[]; // 21 daily amounts, milli-goods
  planned: number; // sum of plan
  bought: number; // milli-goods bought this month
};
export type Firm = {
  money: number;
  inventory: number;
  price: number;
  wage: number;
  dOld: number;
  workers: number[];
  target: number; // N1: target employment L*
  fireMarked: number; // N3: worker to release next month, -1 for none
  demand: number; // milli-goods requested this month, after the affordability cap (A2)
  sales: number; // nanos received this month
};
export type World = { households: Household[]; firms: Firm[] };
// Population, links and every rule parameter of Table 1 that a sweep varies.
// Percents are whole numbers; the defaults are the protocol's.
export type Params = {
  H: number;
  F: number;
  links: number; // k, sellers per household
  gamma: number; // months of full staffing before a wage cut
  thetaPct: number; // price-change adoption probability
  psiPricePct: number;
  psiQuantPct: number;
  beta: number; // firms an unemployed household visits
  piPct: number; // monthly job-search probability of a satisfied employee
  n: number; // most sellers asked in a day
  kappaPct: number; // omega cut after an unemployed month
  cut: "period" | "lasting"; // A8: emergency cut for this month's pay only, or kept as the wage
  oneVacancy: boolean; // S5: a firm keeps at most one open vacancy
};

export const DEFAULTS: Params = {
  H: 1000,
  F: 100,
  links: 7,
  gamma: 24,
  thetaPct: 75,
  psiPricePct: 25,
  psiQuantPct: 25,
  beta: 5,
  piPct: 10,
  n: 7,
  kappaPct: 10,
  cut: "period",
  oneVacancy: false,
};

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
    shortfalls: {},
    plan: [],
    planned: 0,
    bought: 0,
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
      target: l,
      fireMarked: -1,
      demand: 0,
      sales: 0,
    };
  });

  const k = Math.min(links, F);
  const ids = Array.from({ length: F }, (_, i) => i);
  for (const h of households) h.sellers = rng.shuffle(ids).slice(0, k);
  return { households, firms };
}

// Eq 5 and N2. `fullMonths` counts consecutive month ends with no open vacancy.
export type WageState = { wage: number; vacancyLastMonth: boolean; fullMonths: number };

const GAMMA = 24;
const DELTA_PPM = 19_000;

// New wage for the month. A raise takes precedence over a cut. The step is
// floor(w * k / 1e6) with k ~ U{0..19000}, rounded down in both directions (8.4).
export function decideWage(f: WageState, rng: Rng, p: { gamma?: number } = {}): number {
  const raise = f.vacancyLastMonth;
  const cut = !raise && f.fullMonths >= (p.gamma ?? GAMMA);
  if (!raise && !cut) return f.wage;
  const step = Math.floor((f.wage * rng.between(0, DELTA_PPM)) / 1_000_000);
  return raise ? f.wage + step : f.wage - step;
}

export function recordMonthEnd(f: Omit<WageState, "wage">, openVacancies: number): void {
  f.vacancyLastMonth = openVacancies > 0;
  f.fullMonths = openVacancies > 0 ? 0 : f.fullMonths + 1;
}

// Open positions: target minus staff (N1). Unfilled ones carry over.
export const vacancies = (f: Firm): number => Math.max(0, f.target - f.workers.length);

// Eqs 6-7 with the exact bands of 8.7 (lower 0.25 d_old, upper 1 d_old).
// At most one decision per month (fn 18).
export function decideHiring(f: Firm, rng: Rng, p: { oneVacancy?: boolean } = {}): "hire" | "fire" | "none" {
  if (4 * f.inventory < f.dOld) {
    // S5 (oneVacancy): an open vacancy already exists, so no second one.
    if (!(p.oneVacancy && vacancies(f) >= 1)) f.target++;
    return "hire";
  }
  if (f.inventory > f.dOld && f.workers.length > 0) {
    f.fireMarked = f.workers[rng.below(f.workers.length)];
    return "fire";
  }
  return "none";
}

// N3: the marked worker leaves at the start of the next month; the target falls then.
// S5 (oneVacancy): after the release, the target is capped at staff + 1.
export function releaseMarked(w: World, firmIndex: number, p: { oneVacancy?: boolean } = {}): void {
  const f = w.firms[firmIndex];
  if (f.fireMarked >= 0) {
    // A marked worker who already moved on keeps the new job; the decision still stands.
    if (w.households[f.fireMarked].employer === firmIndex) {
      f.workers = f.workers.filter((h) => h !== f.fireMarked);
      w.households[f.fireMarked].employer = -1;
    }
    f.target--;
    f.fireMarked = -1;
  }
  if (p.oneVacancy) f.target = Math.min(f.target, f.workers.length + 1);
}

// A quit leaves a vacancy: the target stays.
export function quit(w: World, household: number): void {
  const f = w.firms[w.households[household].employer];
  f.workers = f.workers.filter((h) => h !== household);
  w.households[household].employer = -1;
}

export type PriceState = { price: number; wage: number; inventory: number; dOld: number };

const NU_PPM = 20_000;
const THETA_PCT = 75;

// Eqs 8-10. Considered only outside the inventory bands. Marginal cost is
// w / 63,000 per milli-good (A1), so bounds are cross-multiplied (8.7):
// raise while p < 1.15 mc, cut while p > 1.025 mc (A4). The new price is
// adopted with probability theta (Calvo).
export function decidePrice(f: PriceState, rng: Rng, p: { thetaPct?: number } = {}): number {
  const raise = 4 * f.inventory < f.dOld && 20 * 63_000 * f.price < 23 * f.wage;
  const cut = f.inventory > f.dOld && 40 * 63_000 * f.price > 41 * f.wage;
  if (!raise && !cut) return f.price;
  const step = Math.floor((f.price * rng.between(0, NU_PPM)) / 1_000_000);
  if (rng.between(0, 99) >= (p.thetaPct ?? THETA_PCT)) return f.price;
  return raise ? f.price + step : f.price - step;
}

export type SearchStats = { fallbacks: number };
export type SearchParams = { psiPricePct?: number; psiQuantPct?: number };

const PSI_PCT = 25;

// 8.6: exact integer weights, walk the cumulative sum in list order. With no
// weight at all, draw uniformly and flag it (N5). Null for no candidates.
export function pickWeighted(
  items: { id: number; weight: number }[],
  rng: Rng,
): { id: number; fallback: boolean } | null {
  if (items.length === 0) return null;
  const total = items.reduce((a, i) => a + i.weight, 0);
  if (total === 0) return { id: items[rng.below(items.length)].id, fallback: true };
  let u = rng.below(total);
  for (const i of items) {
    if (u < i.weight) return { id: i.id, fallback: false };
    u -= i.weight;
  }
  throw new Error("unreachable");
}

// 8.9: sort by each entity's own keyed draw, ties by id.
export function randomOrder(n: number, rng: Rng): number[] {
  const keys = Array.from({ length: n }, () => rng.next());
  return keys
    .map((k, i) => ({ k, i }))
    .sort((a, b) => a.k - b.k || a.i - b.i)
    .map((x) => x.i);
}

// A firm the household is not linked to, drawn by employees (price search, N13).
function drawUnlinked(w: World, h: number, rng: Rng, stats: SearchStats): number | null {
  const linked = w.households[h].sellers;
  const items = w.firms
    .map((f, id) => ({ id, weight: f.workers.length }))
    .filter((x) => !linked.includes(x.id));
  const pick = pickWeighted(items, rng);
  if (pick?.fallback) stats.fallbacks++;
  return pick ? pick.id : null;
}

// Price search: with probability psi compare one random linked firm with one
// unlinked firm; switch when 100 p_new <= 99 p_old (8.7).
export function priceSearch(w: World, h: number, rng: Rng, stats: SearchStats, p: SearchParams = {}): boolean {
  if (rng.between(0, 99) >= (p.psiPricePct ?? PSI_PCT)) return false;
  const hh = w.households[h];
  const slot = rng.below(hh.sellers.length);
  const fresh = drawUnlinked(w, h, rng, stats);
  if (fresh === null) return false;
  if (100 * w.firms[fresh].price > 99 * w.firms[hh.sellers[slot]].price) return false;
  hh.sellers[slot] = fresh;
  return true;
}

// Quantity search: pick a constraining seller by shortfall; with probability
// psi drop it for an unlinked firm drawn by employees (N13, N14).
export function quantitySearch(w: World, h: number, rng: Rng, stats: SearchStats, p: SearchParams = {}): boolean {
  const hh = w.households[h];
  const short = hh.sellers
    .map((id) => ({ id, weight: hh.shortfalls[id] ?? 0 }))
    .filter((x) => x.weight > 0);
  const drop = pickWeighted(short, rng);
  if (!drop) return false;
  if (rng.between(0, 99) >= (p.psiQuantPct ?? PSI_PCT)) return false;
  const fresh = drawUnlinked(w, h, rng, stats);
  if (fresh === null) return false;
  hh.sellers[hh.sellers.indexOf(drop.id)] = fresh;
  return true;
}

export function sellerSearch(w: World, rng: Rng, stats: SearchStats, p: SearchParams = {}): void {
  for (const h of randomOrder(w.households.length, rng)) {
    priceSearch(w, h, rng, stats, p);
    quantitySearch(w, h, rng, stats, p);
  }
}

export type JobParams = { beta?: number; piPct?: number };

const BETA = 5;
const PI_PCT = 10;

// Job search (2.2, A3, N4). Unemployed: visit up to beta firms without
// replacement and take the first vacancy with w >= omega. Employed: satisfied
// (w >= omega) look with probability pi, unsatisfied always; both visit one
// random firm. A satisfied worker needs a strictly higher wage, an unsatisfied
// one w >= omega. A move is a quit (vacancy left behind) plus a hire.
export function jobSearch(w: World, h: number, rng: Rng, p: JobParams = {}): boolean {
  const hh = w.households[h];
  const employed = hh.employer >= 0;
  const current = employed ? w.firms[hh.employer].wage : 0;
  const unsatisfied = employed && current < hh.omega;
  let visits: number[];
  if (!employed) visits = rng.shuffle(w.firms.map((_, i) => i)).slice(0, p.beta ?? BETA);
  else if (unsatisfied || rng.between(0, 99) < (p.piPct ?? PI_PCT)) visits = [rng.below(w.firms.length)];
  else return false;
  for (const i of visits) {
    const f = w.firms[i];
    if (vacancies(f) === 0) continue;
    if (employed && !unsatisfied ? f.wage <= current : f.wage < hh.omega) continue;
    if (employed) quit(w, h);
    f.workers.push(h);
    hh.employer = i;
    return true;
  }
  return false;
}

export function jobSearchAll(w: World, rng: Rng, p: JobParams = {}): void {
  for (const h of randomOrder(w.households.length, rng)) jobSearch(w, h, rng, p);
}

const Q16 = 65_536;
const DAY_UNITS = 21 * Q16;
const MAX_GOODS = 2 ** 20;
const DAYS_ASKED = 7;
const LAMBDA_MILLI = 3_000;

// 8.7: mean of the seller prices, rounded to nearest, ties to even.
export function meanPrice(prices: number[]): number {
  const sum = prices.reduce((a, b) => a + b, 0);
  const k = prices.length;
  const q = Math.floor(sum / k);
  const twice = 2 * (sum - q * k);
  return twice > k || (twice === k && q % 2 === 1) ? q + 1 : q;
}

// Eqs 11-12: c = min(z^0.9, z) for z = m / P goods, as Q16 milli-goods.
// The cap is exact (BigInt). z^0.9 uses f64 Math.pow, which the economist's
// note on ticket 80 allows: the result is never fed back as an exact
// balance, only as a plan, and the error is about 1e-16 relative.
export function plannedConsumption(money: number, price: number): number {
  const goods = money / price / 1000;
  if (goods > MAX_GOODS) throw new Error(`z = ${goods} goods is outside the domain`);
  const capQ16 = Number((BigInt(money) * BigInt(Q16)) / BigInt(price));
  if (goods < 1) return capQ16;
  return Math.min(capQ16, Math.floor(Math.pow(goods, 0.9) * 1000 * Q16));
}

// 8.3: c split over 21 days by cumulative rounding with phase u in [0, 21 * 2^16).
export function dailyAmounts(cQ16: number, u: number): number[] {
  return Array.from(
    { length: 21 },
    (_, d) => Math.floor((cQ16 * (d + 1) + u) / DAY_UNITS) - Math.floor((cQ16 * d + u) / DAY_UNITS),
  );
}

// Start of month, after the searches: plan the month and reset the counters.
export function planMonth(w: World, rng: Rng): void {
  for (const h of w.households) {
    const p = meanPrice(h.sellers.map((s) => w.firms[s].price));
    h.plan = dailyAmounts(plannedConsumption(h.money, p), rng.between(0, DAY_UNITS - 1));
    h.planned = h.plan.reduce((a, b) => a + b, 0);
    h.bought = 0;
    h.shortfalls = {};
  }
}

// 2.3: households in random order visit their sellers in random order, without
// replacement, up to n firms, until 95% of the day's plan is met.
export function buyDay(w: World, day: number, rng: Rng, p: { n?: number } = {}): void {
  for (const hi of randomOrder(w.households.length, rng)) {
    const h = w.households[hi];
    const wanted = h.plan[day] ?? 0;
    if (wanted === 0) continue;
    let got = 0;
    for (const fi of rng.shuffle(h.sellers).slice(0, p.n ?? DAYS_ASKED)) {
      if (100 * got >= 95 * wanted) break;
      const f = w.firms[fi];
      const request = Math.min(wanted - got, Math.floor(h.money / f.price));
      const supplied = Math.min(request, f.inventory);
      const payment = supplied * f.price;
      h.money -= payment;
      f.money += payment;
      f.sales += payment;
      f.inventory -= supplied;
      f.demand += request;
      h.bought += supplied;
      got += supplied;
      if (request > supplied) h.shortfalls[fi] = (h.shortfalls[fi] ?? 0) + request - supplied;
    }
  }
}

// Eqs 13-14: lambda = 3 goods per worker per day.
export function produce(w: World): void {
  for (const f of w.firms) f.inventory += LAMBDA_MILLI * f.workers.length;
}

export type Cut = { firm: number; from: number; to: number };
export type EndStats = { cuts: Cut[] };

const KAPPA_PCT = 10;

// 8.5: shares proportional to wants by cumulative rounding with one phase draw
// u in [0, M). Each share is within 1 of exact, unbiased, and they sum to the
// pool exactly. BigInt because the products pass 2^53.
export function splitProportional(wants: number[], pool: number, rng: Rng): number[] {
  const total = wants.reduce((a, b) => a + b, 0);
  if (total === 0) return wants.map(() => 0);
  const m = BigInt(total);
  const u = BigInt(rng.below(total));
  const big = BigInt(pool);
  let cum = 0n;
  let prev = u / m;
  return wants.map((x) => {
    cum += BigInt(x);
    const cur = (cum * big + u) / m;
    const share = Number(cur - prev);
    prev = cur;
    return share;
  });
}

// 2.4. Wages (A8 emergency cut when the bill is not covered: this month's pay
// only under "period", also the posted wage under "lasting"), buffer and profit
// pool (A9), then the reservation-wage update.
export function endOfMonth(w: World, rng: Rng, stats: EndStats, p: { kappaPct?: number; cut?: Params["cut"] } = {}): void {
  const income = w.households.map(() => 0);
  const profit = w.firms.map(() => 0);
  w.firms.forEach((f, i) => {
    const l = f.workers.length;
    let pay = f.wage;
    if (f.money < f.wage * l) {
      pay = Math.floor(f.money / l);
      const posted = Math.max(pay, 1);
      stats.cuts.push({ firm: i, from: f.wage, to: posted });
      if (p.cut === "lasting") f.wage = posted;
    } else {
      profit[i] = Math.max(0, f.money - f.wage * l - Math.floor((f.wage * l) / 10));
    }
    for (const h of f.workers) {
      w.households[h].money += pay;
      income[h] = pay;
    }
    f.money -= pay * l;
  });

  const pool = profit.reduce((a, b) => a + b, 0);
  const held = w.households.map((h) => h.money);
  if (pool > 0 && held.some((m) => m > 0)) {
    const shares = splitProportional(held, pool, rng);
    w.households.forEach((h, i) => (h.money += shares[i]));
    w.firms.forEach((f, i) => (f.money -= profit[i]));
  }

  w.households.forEach((h, i) => {
    if (h.employer < 0) h.omega = Math.floor((h.omega * (100 - (p.kappaPct ?? KAPPA_PCT))) / 100);
    else if (income[i] > h.omega) h.omega = income[i];
  });
}

export type MonthRecord = {
  unemployedStart: number; // after the fire release, before household search (A7)
  unemployedEnd: number;
  vacancies: number; // open positions after the hiring decisions, before household search
  priceIndex: number; // unweighted mean posted price at month end, nanos per milli-good
  priceIndexWeighted: number; // unit value: sales money over goods sold; the mean if none sold
  firmSizes: number[]; // employees at month end
  firmDemand: number[]; // milli-goods requested
  priceChangeShare: number; // share of firms whose price differs from the month's start (N6)
  unsatisfiedDemand: number; // (planned - bought) / planned (N7)
  output: number; // milli-goods produced
  householdMoney: number;
  firmMoney: number;
  planned: number;
  bought: number;
  emergencyCuts: Cut[];
  fallbacks: number; // weighted-draw fallbacks (N5)
  salesMoney: number;
};

const DAYS = 21;

const sum = (xs: number[]): number => xs.reduce((a, b) => a + b, 0);

export type Stage = "decided" | "searched" | "ended";

// A10: firms decide (release, wage, hire or fire, price), households search
// (sellers, then work) and plan, 21 days of buying then production, then the
// end of month. Burn-in months run but are not recorded.
//
// Test seams: `world` replaces the initial world (cloned, never mutated); when
// given, `start` and the H, F and links of `params` are not used, since the
// world fixes them (the other params still apply). `hook` sees the live world
// after the firms' decisions, after household search and planning, and after
// the end of month (burn-in months included).
export function simulate(opts: {
  start: "ic1" | "ic2";
  seed: number;
  burnIn: number;
  months: number;
  params?: Partial<Params>;
  world?: World;
  hook?: (w: World, month: number, stage: Stage) => void;
}): MonthRecord[] {
  const w = opts.world
    ? structuredClone(opts.world)
    : initialWorld({ start: opts.start, seed: opts.seed, params: opts.params });
  const rng = makeRng(opts.seed, "run");
  const p = { ...DEFAULTS, ...opts.params };
  const memory: Omit<WageState, "wage">[] = w.firms.map(() => ({ vacancyLastMonth: false, fullMonths: 0 }));
  const records: MonthRecord[] = [];

  for (let month = 0; month < opts.burnIn + opts.months; month++) {
    const search: SearchStats = { fallbacks: 0 };
    const end: EndStats = { cuts: [] };

    w.firms.forEach((f, i) => {
      releaseMarked(w, i, { oneVacancy: p.oneVacancy });
      if (month > 0) f.dOld = f.demand; // A2, no day shift
      f.demand = 0;
      f.sales = 0;
    });
    const priceAtStart = w.firms.map((f) => f.price);
    w.firms.forEach((f, i) => {
      f.wage = decideWage({ wage: f.wage, ...memory[i] }, rng, { gamma: p.gamma });
      decideHiring(f, rng, { oneVacancy: p.oneVacancy });
      f.price = decidePrice(f, rng, { thetaPct: p.thetaPct });
    });
    const openVacancies = sum(w.firms.map(vacancies));
    const unemployedStart = w.households.filter((h) => h.employer < 0).length;
    opts.hook?.(w, month, "decided");

    sellerSearch(w, rng, search, p);
    jobSearchAll(w, rng, p);
    planMonth(w, rng);
    opts.hook?.(w, month, "searched");
    for (let day = 0; day < DAYS; day++) {
      buyDay(w, day, rng, { n: p.n });
      produce(w);
    }
    endOfMonth(w, rng, end, p);
    w.firms.forEach((f, i) => recordMonthEnd(memory[i], vacancies(f)));

    opts.hook?.(w, month, "ended");
    if (month < opts.burnIn) continue;
    const planned = sum(w.households.map((h) => h.planned));
    const bought = sum(w.households.map((h) => h.bought));
    const salesMoney = sum(w.firms.map((f) => f.sales));
    const unemployedEnd = w.households.filter((h) => h.employer < 0).length;
    const mean = sum(w.firms.map((f) => f.price)) / w.firms.length;
    // Unit value: total sales money over goods sold. A firm's sales are exact
    // multiples of its price, which is fixed within the month.
    const goodsSold = sum(w.firms.map((f) => f.sales / f.price));
    records.push({
      unemployedStart,
      unemployedEnd,
      vacancies: openVacancies,
      priceIndex: mean,
      priceIndexWeighted: goodsSold > 0 ? salesMoney / goodsSold : mean,
      firmSizes: w.firms.map((f) => f.workers.length),
      firmDemand: w.firms.map((f) => f.demand),
      priceChangeShare: w.firms.filter((f, i) => f.price !== priceAtStart[i]).length / w.firms.length,
      unsatisfiedDemand: planned === 0 ? 0 : (planned - bought) / planned,
      output: LAMBDA_MILLI * DAYS * (w.households.length - unemployedEnd),
      householdMoney: sum(w.households.map((h) => h.money)),
      firmMoney: sum(w.firms.map((f) => f.money)),
      planned,
      bought,
      emergencyCuts: end.cuts,
      fallbacks: search.fallbacks,
      salesMoney,
    });
  }
  return records;
}
