// Writes the Lengnick (2013) engine inputs in docs/docking/lengnick-2013/ (protocol section 6.1).
// Run: node tools/docking/lengnick/generate.ts

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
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
 * Firm f is entity f and household h is entity F + h. Each household gets 7 distinct sellers sampled
 * without replacement (a partial Fisher-Yates shuffle of the firms), one link entity each.
 */
function linkGroups(draw: (low: number, high: number) => number) {
  const groups = [];
  for (let h = 0; h < H; h++) {
    const firms = Array.from({ length: F }, (_, f) => f);
    for (let s = 0; s < SELLERS; s++) {
      const j = draw(s, F - 1);
      [firms[s], firms[j]] = [firms[j], firms[s]];
      groups.push({
        entity_type: "link",
        count: 1,
        values: [["buyer", spread("household", F + h, 1)], ["seller", spread("firm", firms[s], 1)]],
        stocks: [],
      });
    }
  }
  return groups;
}

/** `slots` firm indices, each firm `slots / F` times, in Fisher-Yates order: the keyed shuffle of workers. */
function shuffledWorkers(draw: (low: number, high: number) => number, slots: number) {
  const firms = Array.from({ length: slots }, (_, i) => i % F);
  for (let i = slots - 1; i > 0; i--) {
    const j = draw(0, i);
    [firms[i], firms[j]] = [firms[j], firms[i]];
  }
  return firms;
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
    mod("adaptive_expectations", [["agent", str("firm")], ["observed", str("requested")], ["expected", str("d_old")], ["carry", str("d_carry")], ["speed", int(100)], ["every", month], ["at", start], ["sum", str("requested_sum")], ["add_phase", str("settlement")]]),
    mod("vacancy_wage", [["firm", str("firm")], ["every", month], ["at", start], ["delta_ppm", int(19_000)], ["gamma", int(24)]]),
    mod("snapshot", [["type", str("firm")], ["from", str("price")], ["to", str("price_start")], ["every", month], ["at", start]]),
    mod("inventory_pricing", [
      ["worker", str("household")], ["firm", str("firm")], ["good", str("good")], ["demand", str("d_old")], ["every", month], ["at", start],
      ["target", str("target")], ["marked", str("marked")],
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
    // protocol amendment 2026-12-28, A8: emergency cut applies to this month's pay only
    mod("employment", [["worker", str("household")], ["firm", str("firm")], ["labour", str("labour")], ["money", str("money")], ["every", month], ["cut", str("period")], ["cut_size", str("wage_cut_ppm")]]),
    mod("reservation_wage", [["worker", str("household")], ["every", month], ["cut_pct", int(10)]]),
    mod("mean_price", [["agent", str("household")], ["seller", str("firm")], ["price", str("price")], ["mean", str("mean")], ["every", month], ["at", start], ["link", str("link")], ["phase", str("planning")]]),
    mod("planned_spending", [["agent", str("household")], ["money", str("money")], ["price", str("mean")], ["plan", str("plan")], ["unpriced", str("unpriced")], ["every", month], ["at", start], ["alpha_num", int(9)], ["alpha_den", int(10)], ["price_unit", int(1_000)], ["plan_unit", int(1_000)]]),
    mod("payout", [["holder", str("household")], ["firm", str("firm")], ["money", str("money")], ["every", month], ["buffer_ppm", int(100_000)]]),
  ];
}

/** The manifest both starts share: modules, types and calendar. Only `initial` (firms, households) differs. */
function manifest(name: string, firms: unknown[], households: unknown[], links: unknown[]) {
  return {
    format: 1,
    name,
    version: 1,
    engine: "0.1.0",
    modules: modules(),
    absent: ABSENT,
    entity_types: [
      { name: "household", version: 1, properties: [...["money", "reservation_wage", "income", "worked", "plan", "unpriced", "mean", "fallbacks"].map((n) => whole(n)), whole("wage", 1), whole("hours", 1), flag("jobless"), reference("employer"), reference("employer_start")] },
      { name: "firm", version: 1, properties: [...["money", "price_start", "d_old", "d_carry", "employees", "vacancies", "vacancies_start", "target", "requested", "sold", "requested_sum", "full_periods"].map((n) => whole(n)), whole("wage", 1), whole("price", 1), whole("wage_cut_ppm"), reference("marked")] },
      { name: "link", version: 1, properties: [reference("buyer"), reference("seller"), whole("shortfall"), whole("shortfall_sum")] },
    ],
    resources: [
      { name: "labour", unit: "worker-day", nature: "Renewable", storable: false, transformable: true, transferable: true, location_dependent: false },
      { name: "good", unit: "milli-good", nature: "Consumable", storable: true, transformable: true, transferable: true, location_dependent: false },
    ],
    initial: [...firms, ...households, ...links],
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
  const draw = drawer("lengnick-2013/ic1/init");
  const works = shuffledWorkers(draw, H);
  const households = works.map((f) => ({
    entity_type: "household",
    count: 1,
    values: [["money", int(100 * UNIT)], ["reservation_wage", int(60 * UNIT)], ["jobless", { Boolean: false }], ["employer", spread("firm", f, 1)]],
    stocks: [],
  }));
  return manifest("lengnick 2013 ic1", firms, households, linkGroups(draw));
}

/** IC-1 with an authority that issues money (ticket 84): same twelve months, since the issued amount is 0. */
export function ic1Helicopter() {
  const base = ic1();
  return {
    ...base,
    name: "lengnick 2013 ic1 helicopter",
    modules: base.modules.map((m) =>
      m.id === "fixed_money"
        ? mod("issued_money", [["property", str("money")], ["issuer", str("authority")], ["holder", str("household,firm")], ["amount", int(0)], ["every", month], ["at", start], ["scale_ppm", "Null"], ["once", "Null"]])
        : m,
    ),
    absent: ABSENT.filter((a) => a !== "Institutions"),
    entity_types: [...base.entity_types, { name: "authority", version: 1, properties: [whole("issued"), whole("destroyed")] }],
    initial: [...base.initial, { entity_type: "authority", count: 1, values: [], stocks: [] }],
  };
}

/**
 * The fixed draw of IC-1 and IC-2: splitmix64 seeded by the FNV-1a hash of the text, integers only. Not the
 * kernel's `init` stream (a manifest cannot draw one value from another), so every seed of the label shares it.
 */
function drawer(text: string) {
  const M = (1n << 64n) - 1n;
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(text)) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & M;
  let state = hash;
  /** Uniform whole number from low to high, both included (modulo bias at worst about 2^-27.5, for the money draw). */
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
  const network = drawer("lengnick-2013/ic2/network");
  const works = shuffledWorkers(network, H - H / 10);
  const households = [];
  let employed = 0;
  for (let h = 0; h < H; h++) {
    const jobless = h % 10 === 9;
    const values = [["money", int(draw(50 * UNIT, 150 * UNIT))], ["reservation_wage", int(draw(48 * UNIT, 72 * UNIT))], ["jobless", { Boolean: jobless }]];
    if (!jobless) values.push(["employer", spread("firm", works[employed++], 1)]);
    households.push({ entity_type: "household", count: 1, values, stocks: [] });
  }
  return manifest("lengnick 2013 ic2", firms, households, linkGroups(network));
}

/** SipHash-2-4 of the text's UTF-8 bytes under the key (0, 0): the kernel's `hash_text` (ADR 0004). */
export function hashText(text: string): bigint {
  const M = (1n << 64n) - 1n;
  const rotl = (x: bigint, b: bigint) => ((x << b) | (x >> (64n - b))) & M;
  const v = [0x736f6d6570736575n, 0x646f72616e646f6dn, 0x6c7967656e657261n, 0x7465646279746573n];
  const round = () => {
    v[0] = (v[0] + v[1]) & M; v[1] = rotl(v[1], 13n) ^ v[0]; v[0] = rotl(v[0], 32n);
    v[2] = (v[2] + v[3]) & M; v[3] = rotl(v[3], 16n) ^ v[2];
    v[0] = (v[0] + v[3]) & M; v[3] = rotl(v[3], 21n) ^ v[0];
    v[2] = (v[2] + v[1]) & M; v[1] = rotl(v[1], 17n) ^ v[2]; v[2] = rotl(v[2], 32n);
  };
  const bytes = new TextEncoder().encode(text);
  const word = (from: number, to: number) => {
    let m = 0n;
    for (let i = to - 1; i >= from; i--) m = (m << 8n) | BigInt(bytes[i]);
    return m;
  };
  const whole = bytes.length - (bytes.length % 8);
  for (let i = 0; i < whole; i += 8) {
    const m = word(i, i + 8);
    v[3] ^= m; round(); round(); v[0] ^= m;
  }
  const last = word(whole, bytes.length) | (BigInt(bytes.length & 0xff) << 56n);
  v[3] ^= last; round(); round(); v[0] ^= last;
  v[2] ^= 0xffn;
  round(); round(); round(); round();
  return v[0] ^ v[1] ^ v[2] ^ v[3];
}

const yes = { Boolean: true };
const override = (module: string, parameter: string, value: unknown) => ({ module, parameter, value });

/**
 * Ticket 67's series as runner metrics (its Decision 4), monthly. Firm size by demand (C5) reads `requested_sum`:
 * the day's asks are added in settlement, and the update that resets the sum runs on the next month's first
 * tick (information), so at the month-end row the sum holds all 21 days.
 */
function metrics() {
  const own = (entity_type: string, property: string) => ({ entity_type, property });
  return [
    { name: "unemployed_start", count: "household", where: { property: "employer_start", null: true } },
    { name: "unemployed_end", count: "household", where: { property: "employer", null: true } },
    { name: "vacancies", total: { ...own("firm", "vacancies_start"), over: "end" } },
    { name: "price_index", distribution: own("firm", "price") },
    { name: "sales_money", flow: { change: "increase", property: "money", entity_type: "firm" } },
    { name: "sales_goods", flow: { change: "transferred", resource: "good", entity_type: "household" } },
    { name: "firm_size", values: own("firm", "requested_sum") },
    { name: "price_changed", count: "firm", where: { property: "price", differs_from: "price_start" } },
    { name: "firms", count: "firm" },
    { name: "planned", total: { ...own("household", "plan"), over: "end" } },
  ];
}

/** Ticket 88: money by type, idle firms, wage cuts and their size (employment writes `wage_cut_ppm`), the wage distribution. */
const cutAndMoneyMetrics = () => {
  const money = (entity_type: string) => ({ total: { entity_type, property: "money", over: "end" } });
  return [
    { name: "money_households", ...money("household") },
    { name: "money_firms", ...money("firm") },
    { name: "idle_firms", count: "firm", where: { property: "employees", at_most: 0 } },
    { name: "wage_cuts", flow: { change: "events", event: "wage_cut" } },
    { name: "cuts_5pct", count: "firm", where: { property: "wage_cut_ppm", at_least: 50_000 } },
    { name: "cuts_10pct", count: "firm", where: { property: "wage_cut_ppm", at_least: 100_000 } },
    { name: "wage", distribution: { entity_type: "firm", property: "wage" } },
  ];
};

const numbered = (label: string, runs: number) => Array.from({ length: runs }, (_, i) => `${label}/${i}`);

/**
 * One experiment file of protocol 6.2 (firm_size, which P4 reads, only for main, ic2 and the pilots): `runs` seeds hash_text("lengnick-2013/<label>/<i>") unless `seedTexts` names them,
 * `months` of 21 days. A label with a slash is a file in a subfolder, one level up per part of the label.
 */
function experiment(label: string, initial: string, runs: number, months: number, scenarios: { name: string; overrides: unknown[] }[], sweeps: unknown[] = [], extra: unknown[] = [], seedTexts = numbered(label, runs)) {
  const seeds = seedTexts.map((text) => `@@${hashText(`lengnick-2013/${text}`)}@@`);
  return { manifest: `${"../".repeat(label.split("/").length)}${initial}`, days: months * 21, every: 21, seeds, baseline: scenarios[0].name, scenarios, sweeps, metrics: [...metrics().filter((m) => m.name !== "firm_size" || /^(main|ic2|pilot)/.test(label)), ...extra], events: [] };
}

const issued = { name: "issued", total: { entity_type: "authority", property: "issued", over: "end" } };
const drop = (ppm: number, once: number) => ({ name: "drop", overrides: [override("issued_money", "scale_ppm", int(ppm)), override("issued_money", "once", int(once))] });

/** p7c: base against a 5% drop on the day after `tick`, 125 seeds from a checkpoint cut at `tick`. Written at run time (ticket 81), so not in experiments(). */
export function p7c(tick: number) {
  if (!Number.isInteger(tick) || tick <= 0 || tick % 21 !== 0) throw new Error(`p7c tick ${tick} must be a positive multiple of 21`);
  return experiment("p7c", "ic1-helicopter.json", 125, 60, [{ name: "base", overrides: [] }, drop(50_000, tick + 1)], [], [...cutAndMoneyMetrics(), issued]);
}

/**
 * The experiment files that can be built from overrides of ic1 and ic2, and p6's 50 files on the helicopter
 * variant. The p7c files are written at run time (ticket 81) via p7c(tick).
 */
export function experiments() {
  const base = [{ name: "base", overrides: [] }];
  // One file per seed, `<label>/<i>`, as p6 does.
  const perSeed = (label: string, runs: number, build: (file: string) => unknown) => Array.from({ length: runs }, (_, i) => [`${label}/${i}`, build(`${label}/${i}`)] as const);
  const sens = (label: string, overrides: unknown[], initial = "ic1.json", extra: unknown[] = []) => perSeed(label, 20, (file) => experiment(file, initial, 1, 2_000, [{ name: label, overrides }], [], [...cutAndMoneyMetrics(), ...extra], [file]));
  const pilot = (scenarios: { name: string; overrides: unknown[] }[]) => experiment("pilot", "ic1.json", 3, 600, scenarios, [], [
    { name: "idle_firms", count: "firm", where: { property: "employees", at_most: 0 } },
    { name: "wage_cuts", flow: { change: "events", event: "wage_cut" } },
    { name: "wage", distribution: { entity_type: "firm", property: "wage" } },
  ], numbered("main", 3));
  const sweep = (name: string, module: string, parameter: string, values: number[]) => ({ name, module, parameter, values: values.map(int) });
  // p6 (ticket 84): run i is one seed, base and a one-off drop of x_i ppm of money on the first day of month 1001.
  const p6 = Array.from({ length: 50 }, (_, i) => {
    const x = Number(hashText(`lengnick-2013/p6/${i}/helicopter`) % 1_000_001n);
    const dropped = drop(x, 21_001);
    return [`p6/${i}`, experiment(`p6/${i}`, "ic1-helicopter.json", 1, 1_600, [...base, dropped], [], [...cutAndMoneyMetrics(), issued], [`p6/${i}`])] as const;
  });
  return Object.fromEntries([
    ...p6,
    ...perSeed("main", 100, (file) => experiment(file, "ic1.json", 1, 7_000, base, [], cutAndMoneyMetrics(), [file])),
    // Ticket 87's pilot, not a 6.2 label: main's first 3 seeds, 600 months.
    ["pilot", pilot(base)],
    // Ticket 92 (protocol amendment 2026-12-28, second): the pilot with the S5 override.
    ["pilot-S5", pilot([{ name: "base", overrides: [override("inventory_pricing", "one_vacancy", yes)] }])],
    ...perSeed("ic2", 20, (file) => experiment(file, "ic2.json", 1, 7_000, base, [], cutAndMoneyMetrics(), [file])),
    // Ticket 100 (amendment 2026-12-29, second): the money-circulation run, daily, money by type only.
    ["circ", { ...experiment("circ", "ic1.json", 1, 1_120, base), every: 1, metrics: cutAndMoneyMetrics().filter((m) => m.name.startsWith("money_")) }],
    ...perSeed("p7h", 20, (file) => experiment(file, "ic1-helicopter.json", 1, 1_600, base, [], cutAndMoneyMetrics(), [file])),
    ...perSeed("p8", 50, (file) => experiment(file, "ic1.json", 1, 2_000, base, [
      sweep("kappa", "reservation_wage", "cut_pct", [0, 5, 15, 20, 30, 50]),
      sweep("theta", "inventory_pricing", "adopt_ppm", [100_000, 200_000, 300_000, 500_000, 1_000_000]),
      sweep("k", "planned_shopping", "known", [3, 4, 5, 6, 10]),
    ], cutAndMoneyMetrics(), [file])),
    ...sens("sens-S1", [override("planned_shopping", "sold", str("sold")), override("adaptive_expectations", "observed", str("sold"))]),
    ...sens("sens-S2", [], "ic2.json"),
    // S3 (A7): V and U both at month end, so this label also records V at the end of the month.
    ...sens("sens-S3", [], "ic1.json", [{ name: "vacancies_end", total: { entity_type: "firm", property: "vacancies", over: "end" } }]),
    ...sens("sens-S4", [override("employment", "cut", str("lasting"))]),
    ...sens("sens-S5", [override("inventory_pricing", "one_vacancy", yes)]),
    ...sens("sens-S6", [override("vacancy_wage", "reset", yes)]),
    ...sens("sens-S7", [override("planned_shopping", "replacement", yes), override("job_search", "replacement", yes)]),
    ...sens("sens-S8", [override("planned_shopping", "search_weight_offset", int(1))]),
    ...sens("sens-S9", [override("planned_shopping", "known", int(10)), override("planned_shopping", "visits", int(10))]),
    ...sens("sens-S10", [override("planned_shopping", "uniform_replacement", yes)]),
  ]);
}

// Seeds are 64-bit, beyond a JS number: written as marked text, then as bare digits.
const fileText = (file: unknown) => JSON.stringify(file, null, 2).replace(/"@@(\d+)@@"/g, "$1") + "\n";

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [mode, tick] = process.argv.slice(2);
  if (mode === "p7c") {
    // Run time (ticket 81): the file for one cut tick goes to stdout, nothing is written.
    try {
      process.stdout.write(fileText(p7c(Number(tick))));
    } catch (error) {
      console.error((error as Error).message);
      process.exit(1);
    }
  } else {
    const dir = fileURLToPath(new URL("../../../docs/docking/lengnick-2013/", import.meta.url));
    writeFileSync(`${dir}ic1.json`, JSON.stringify(ic1(), null, 2) + "\n");
    writeFileSync(`${dir}ic1-helicopter.json`, JSON.stringify(ic1Helicopter(), null, 2) + "\n");
    writeFileSync(`${dir}ic2.json`, JSON.stringify(ic2(), null, 2) + "\n");
    for (const [label, file] of Object.entries(experiments())) {
      const path = `${dir}experiments/${label}.json`;
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, fileText(file));
    }
  }
}
