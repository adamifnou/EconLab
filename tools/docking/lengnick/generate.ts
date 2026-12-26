// Writes the Lengnick (2013) engine inputs in docs/docking/lengnick-2013/ (protocol section 6.1).
// Run: node tools/docking/lengnick/generate.ts

import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const UNIT = 1_000_000_000; // money: nanos
const GOOD = 1_000; // goods: milli-goods
const H = 1_000;
const F = 100;
const SELLERS = 7;
const CATEGORIES = ["Behavior", "Information", "Demographics", "Production", "Allocation", "Finance", "Ownership", "Institutions", "ExternalSector"];

const whole = (name: string, mutable = true) => ({ name, value_type: { Integer: { min: 0, max: null } }, optional: false, default: { Integer: 0 }, unit: null, mutable });
const flag = (name: string) => ({ name, value_type: "Boolean", optional: false, default: { Boolean: false }, unit: null, mutable: true });
const reference = (name: string) => ({ name, value_type: "Reference", optional: true, default: "Null", unit: null, mutable: true });
const int = (n: number) => ({ Integer: n });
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

export function ic1() {
  return {
    format: 1,
    name: "lengnick 2013 ic1",
    version: 1,
    engine: "0.1.0",
    modules: [],
    absent: CATEGORIES,
    entity_types: [
      { name: "household", version: 1, properties: [whole("money"), whole("reservation_wage"), flag("jobless"), reference("employer")] },
      { name: "firm", version: 1, properties: [whole("money"), whole("wage"), whole("price"), whole("d_old"), whole("employees")] },
      { name: "link", version: 1, properties: [reference("buyer"), reference("seller")] },
    ],
    resources: [{ name: "good", unit: "milli-good", nature: "Consumable", storable: true, transformable: true, transferable: true, location_dependent: false }],
    initial: [
      {
        entity_type: "firm",
        count: F,
        values: [["money", int(60 * UNIT)], ["wage", int(60 * UNIT)], ["price", int(1_000_000)], ["d_old", int(600 * GOOD)], ["employees", int(H / F)]],
        stocks: [["good", 360 * GOOD]],
      },
      {
        entity_type: "household",
        count: H,
        values: [["money", int(100 * UNIT)], ["reservation_wage", int(60 * UNIT)], ["jobless", { Boolean: false }], ["employer", spread("firm", 0, F)]],
        stocks: [],
      },
      ...linkGroups(),
    ],
    calendar: { unit: "day", periods: [{ name: "month", ticks: 21 }] },
    phases: ["demographics", "policy", "information", "planning", "production", "allocation", "settlement", "insolvency"],
    seed: 1,
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dir = fileURLToPath(new URL("../../../docs/docking/lengnick-2013/", import.meta.url));
  writeFileSync(`${dir}ic1.json`, JSON.stringify(ic1(), null, 2) + "\n");
}
