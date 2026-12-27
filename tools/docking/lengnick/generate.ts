// Writes the Lengnick (2013) engine inputs in docs/docking/lengnick-2013/ (protocol section 6.1).
// Run: node tools/docking/lengnick/generate.ts

import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const UNIT = 1_000_000_000; // money: nanos
const GOOD = 1_000; // goods: milli-goods
const H = 1_000;
const F = 100;
const SELLERS = 7;
const ABSENT = ["Demographics", "Ownership", "Institutions", "ExternalSector"];

const whole = (name: string, min = 0) => ({ name, value_type: { Integer: { min, max: null } }, optional: false, default: { Integer: min }, unit: null, mutable: true });
const flag = (name: string) => ({ name, value_type: "Boolean", optional: false, default: { Boolean: false }, unit: null, mutable: true });
const reference = (name: string) => ({ name, value_type: "Reference", optional: true, default: "Null", unit: null, mutable: true });
const int = (n: number) => ({ Integer: n });
const str = (v: string) => ({ String: v });
const mod = (id: string, parameters: [string, unknown][]) => ({ id, version: 1, parameters });
const month = str("month");
const start = str("start");
const spread = (entity_type: string, first: number, over: number) => ({ Spread: { entity_type, first, over } });

/**
 * Firm f is entity f and household h is entity F + h. Link group s gives household h the seller
 * (h - s) mod F, for s = 0..6: a spread only counts up, so the households s..H-1 come in one group
 * (seller index i mod F) and the wrapped households 0..s-1 in another (sellers F-s..F-1). Seven
 * distinct offsets give 7 distinct sellers per household and 70 links to every firm.
 */
function linkGroups() {
  const group = (count: number, buyer: number, seller: number, over: number, sellerOver: number) => ({
    entity_type: "link",
    count,
    values: [["buyer", spread("household", F + buyer, over)], ["seller", spread("firm", seller, sellerOver)]],
    stocks: [],
  });
  const groups = [];
  for (let s = 0; s < SELLERS; s++) {
    groups.push(group(H - s, s, 0, H - s, F));
    if (s > 0) groups.push(group(s, 0, F - s, s, s));
  }
  return groups;
}

// d_old is kept by adaptive_expectations in hundredths of a milli-good, while inventory_pricing compares
// stock in milli-goods: 600 goods is 600 x 1,000 x 100 hundredths, and the bands (Table 1: 0.25 and 1)
// are divided by 100 to 2,500 and 10,000 ppm, so the comparison is exact.
/**
 * In manifest order, which is the order within a phase on a month's first tick (ticket 83): d_old
 * and last month's fire in information; then in planning the wage, the price snapshot, the hire
 * and price decision, the vacancy and employer snapshots, the search, job search, the work step,
 * the mean price and the plan. Ticket 82: `planned_shopping` replaces `adjusting_prices`.
 */
function modules() {
  return [
    mod("fixed_money", [["property", str("money")]]),
    mod("recipe", [["producer", str("firm")], ["labour", str("labour")], ["good", str("good")], ["labour_per_batch", int(1)], ["good_per_batch", int(3 * GOOD)]]),
    mod("adaptive_expectations", [["agent", str("firm")], ["observed", str("requested")], ["expected", str("d_old")], ["carry", str("d_carry")], ["speed", int(100)], ["every", month], ["sum", str("requested_sum")]]),
    mod("vacancy_wage", [["firm", str("firm")], ["every", month], ["at", start], ["delta_ppm", int(19_000)], ["gamma", int(24)]]),
    mod("snapshot", [["type", str("firm")], ["from", str("price")], ["to", str("price_start")], ["every", month], ["at", start]]),
    mod("inventory_pricing", [
      ["worker", str("household")], ["firm", str("firm")], ["good", str("good")], ["demand", str("d_old")], ["every", month], ["at", start],
      ["target", str("target")], ["marked", str("marked")], ["one_vacancy", { Boolean: true }],
      ["lower_band_ppm", int(2_500)], ["upper_band_ppm", int(10_000)], ["lower_bound_ppm", int(1_025_000)], ["upper_bound_ppm", int(1_150_000)],
      ["raise_ppm", int(20_000)], ["cut_ppm", int(20_000)], ["adopt_ppm", int(750_000)], ["output", int(21 * 3 * GOOD)],
    ]),
    mod("snapshot", [["type", str("firm")], ["from", str("vacancies")], ["to", str("vacancies_start")], ["every", month], ["at", start]]),
    mod("snapshot", [["type", str("household")], ["from", str("employer")], ["to", str("employer_start")], ["every", month], ["at", start]]),
    mod("planned_shopping", [
      ["household", str("household")], ["producer", str("firm")], ["good", str("good")], ["money", str("money")], ["link", str("link")],
      ["plan", str("plan")], ["plan_period", month], ["plan_scale", int(65_536)], ["known", int(SELLERS)], ["visits", int(SELLERS)], ["stop_percent", int(95)], ["eat", { Boolean: true }],
      ["search_period", month], ["price_search_ppm", int(250_000)], ["switch_percent", int(1)], ["quantity_search_ppm", int(250_000)],
      ["search_weight", str("employees")], ["requested", str("requested")], ["shortfall", str("shortfall")], ["shortfall_sum", str("shortfall_sum")],
    ]),
    mod("job_search", [["worker", str("household")], ["firm", str("firm")], ["every", month], ["at", start], ["accept", str("first")], ["sample", int(5)], ["on_the_job_ppm", int(100_000)]]),
    mod("employment", [["worker", str("household")], ["firm", str("firm")], ["labour", str("labour")], ["money", str("money")], ["every", month]]),
    mod("reservation_wage", [["worker", str("household")], ["every", month], ["cut_pct", int(10)]]),
    mod("mean_price", [["agent", str("household")], ["seller", str("firm")], ["price", str("price")], ["mean", str("mean")], ["every", month], ["at", start], ["link", str("link")], ["phase", str("planning")]]),
    mod("planned_spending", [["agent", str("household")], ["money", str("money")], ["price", str("mean")], ["plan", str("plan")], ["unpriced", str("unpriced")], ["every", month], ["at", start], ["alpha_num", int(9)], ["alpha_den", int(10)], ["price_unit", int(1_000)], ["plan_unit", int(1_000)]]),
    mod("payout", [["holder", str("household")], ["firm", str("firm")], ["money", str("money")], ["every", month], ["buffer_ppm", int(100_000)]]),
  ];
}

/** The manifest both starts share: modules, types and calendar. Only `initial` (firms, households) differs. */
function manifest(name: string, firms: unknown[], households: unknown[]) {
  return {
    format: 1,
    name,
    version: 1,
    engine: "0.1.0",
    modules: modules(),
    absent: ABSENT,
    entity_types: [
      { name: "household", version: 1, properties: [...["money", "reservation_wage", "income", "worked", "plan", "unpriced", "mean", "fallbacks"].map((n) => whole(n)), whole("wage", 1), whole("hours", 1), flag("jobless"), reference("employer"), reference("employer_start")] },
      { name: "firm", version: 1, properties: [...["money", "price_start", "d_old", "d_carry", "employees", "vacancies", "vacancies_start", "target", "requested", "requested_sum", "full_periods"].map((n) => whole(n)), whole("wage", 1), whole("price", 1), reference("marked")] },
      { name: "link", version: 1, properties: [reference("buyer"), reference("seller"), whole("shortfall"), whole("shortfall_sum")] },
    ],
    resources: [
      { name: "labour", unit: "worker-day", nature: "Renewable", storable: false, transformable: true, transferable: true, location_dependent: false },
      { name: "good", unit: "milli-good", nature: "Consumable", storable: true, transformable: true, transferable: true, location_dependent: false },
    ],
    initial: [...firms, ...households, ...linkGroups()],
    calendar: { unit: "day", periods: [{ name: "month", ticks: 21 }] },
    phases: ["demographics", "policy", "information", "planning", "allocation", "production", "settlement", "insolvency"],
    seed: 1,
  };
}

const FIRM_STOCK: [string, number][] = [["good", 360 * GOOD]];

export function ic1() {
  const firms = [{
    entity_type: "firm",
    count: F,
    values: [["money", int(60 * UNIT)], ["wage", int(60 * UNIT)], ["price", int(1_000_000)], ["d_old", int(600 * GOOD * 100)], ["employees", int(H / F)]],
    stocks: FIRM_STOCK,
  }];
  const households = [{
    entity_type: "household",
    count: H,
    values: [["money", int(100 * UNIT)], ["reservation_wage", int(60 * UNIT)], ["jobless", { Boolean: false }], ["employer", spread("firm", 0, F)]],
    stocks: [],
  }];
  return manifest("lengnick 2013 ic1", firms, households);
}

/**
 * The fixed draw of IC-2: splitmix64 seeded by the FNV-1a hash of the text, integers only. Not the
 * kernel's `init` stream (a manifest cannot draw one value from another), so every ic2 seed shares it.
 */
function drawer(text: string) {
  const M = (1n << 64n) - 1n;
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(text)) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & M;
  let state = hash;
  /** Uniform whole number from low to high, both included (modulo bias below 2^-40). */
  return (low: number, high: number) => {
    state = (state + 0x9e3779b97f4a7c15n) & M;
    let z = state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & M;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & M;
    z ^= z >> 31n;
    return low + Number(z % BigInt(high - low + 1));
  };
}

/** IC-2 (protocol 6.1): 10% jobless, omega and wages x[0.8, 1.2] of 60, price x[0.9, 1.1] of 1.05 w / 63, money in [50, 150]. */
export function ic2() {
  const draw = drawer("lengnick-2013/ic2/init");
  const firms = [];
  for (let f = 0; f < F; f++) {
    const wage = draw(48 * UNIT, 72 * UNIT);
    // The implied price in nanos per milli-good is 1.05 w / 63,000 = w / 60,000: exact integer bounds.
    const price = draw(Math.ceil((wage * 9) / 600_000), Math.floor((wage * 11) / 600_000));
    firms.push({
      entity_type: "firm",
      count: 1,
      values: [["money", int(60 * UNIT)], ["wage", int(wage)], ["price", int(price)], ["d_old", int(600 * GOOD * 100)], ["employees", int(0.9 * H / F)]],
      stocks: FIRM_STOCK,
    });
  }
  const households = [];
  let employed = 0;
  for (let h = 0; h < H; h++) {
    const jobless = h % 10 === 9;
    const values = [["money", int(draw(50 * UNIT, 150 * UNIT))], ["reservation_wage", int(draw(48 * UNIT, 72 * UNIT))], ["jobless", { Boolean: jobless }]];
    if (!jobless) values.push(["employer", spread("firm", employed++ % F, 1)]);
    households.push({ entity_type: "household", count: 1, values, stocks: [] });
  }
  return manifest("lengnick 2013 ic2", firms, households);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dir = fileURLToPath(new URL("../../../docs/docking/lengnick-2013/", import.meta.url));
  writeFileSync(`${dir}ic1.json`, JSON.stringify(ic1(), null, 2) + "\n");
  writeFileSync(`${dir}ic2.json`, JSON.stringify(ic2(), null, 2) + "\n");
}
