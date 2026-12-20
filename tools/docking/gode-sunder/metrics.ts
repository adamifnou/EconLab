// Period records and the protocol's efficiency, dispersion and price measures (protocol 5 and 8).
// Everything is an integer until the final division and square root.

import { sum } from "./stats.ts";

export type Trade = { buyer: number; seller: number; price: number; value: number; cost: number };
export type Period = { trades: Trade[]; capped: boolean };
export type Schedules = { buyers: number[][]; sellers: number[][] };

type Group = { entity_type: string; count: number; values: [string, { String?: string }][] };
type Change = [number, string, number];
export type EventRecord = { scenario: string; tick: number; kind: string; related: number[]; changes: Change[] };

/** Each side's traders' limits, in manifest order with groups expanded by count. */
export function schedulesOf(manifest: { initial: Group[] }): Schedules {
  const out: Schedules = { buyers: [], sellers: [] };
  for (const g of manifest.initial) {
    const text = g.values.find(([name]) => name === "limits")?.[1].String ?? "";
    const limits = text === "" ? [] : text.split(" ").map(Number);
    const side = g.entity_type === "buyer" ? out.buyers : out.sellers;
    for (let i = 0; i < g.count; i++) side.push(limits);
  }
  return out;
}

/** One period per tick (empty ticks included) from the scenario's `trade` and `cap` event records. */
export function periodsOf(
  output: { events: EventRecord[] },
  manifest: { initial: Group[] },
  scenario: string,
  days: number,
): Period[] {
  // Entity ids follow the manifest's order; map each to its index on its own side.
  const index = new Map<number, number>();
  const seen = { buyer: 0, seller: 0 };
  let id = 0;
  for (const g of manifest.initial) {
    for (let i = 0; i < g.count; i++) index.set(id++, seen[g.entity_type as "buyer" | "seller"]++);
  }
  const periods: Period[] = Array.from({ length: days }, () => ({ trades: [], capped: false }));
  for (const e of output.events) {
    if (e.scenario !== scenario) continue;
    const period = periods[e.tick - 1];
    if (e.kind === "cap") period.capped = true;
    if (e.kind !== "trade") continue;
    const [buyer, seller] = e.related;
    // A change of zero (a zero-surplus trade's surplus) is not recorded.
    const change = (entity: number, name: string): number => e.changes.find((c) => c[0] === entity && c[1] === name)?.[2] ?? 0;
    const price = change(seller, "money");
    period.trades.push({
      buyer: index.get(buyer)!,
      seller: index.get(seller)!,
      price,
      value: change(buyer, "surplus") + price,
      cost: price - change(seller, "surplus"),
    });
  }
  return periods;
}

/** Realised surplus and the maximum surplus: value minus cost over the ranks where value exceeds cost. */
export function efficiency(period: Period, schedules: Schedules): { realised: number; max: number } {
  const values = schedules.buyers.flat().sort((a, b) => b - a);
  const costs = schedules.sellers.flat().sort((a, b) => a - b);
  const max = sum(values.map((v, r) => (r < costs.length && v > costs[r] ? v - costs[r] : 0)));
  return { realised: sum(period.trades.map((t) => t.value - t.cost)), max };
}

/** Efficiency in percent: realised surplus over the maximum. */
export function percent(period: Period, schedules: Schedules): number {
  const { realised, max } = efficiency(period, schedules);
  return (100 * realised) / max;
}

/** RMS deviation from the equilibrium price over the last ceil(n/3) trades; null with no trades. */
export function rmsdLastThird(period: Period, equilibrium: number, options: { dropZeroSurplus?: boolean } = {}): number | null {
  const trades = options.dropZeroSurplus ? period.trades.filter((t) => t.value !== t.cost) : period.trades;
  if (trades.length === 0) return null;
  const last = trades.slice(trades.length - Math.ceil(trades.length / 3));
  return Math.sqrt(sum(last.map((t) => (t.price - equilibrium) ** 2)) / last.length);
}

/** Profit dispersion (fn 9): RMS gap between each trader's profit and its profit at the equilibrium price. */
export function dispersion(period: Period, schedules: Schedules, equilibrium: number): number {
  const buyers = schedules.buyers.map((limits) => sum(limits.filter((v) => v > equilibrium).map((v) => v - equilibrium)));
  const sellers = schedules.sellers.map((limits) => sum(limits.filter((c) => c < equilibrium).map((c) => equilibrium - c)));
  const profit = (n: number, of: (t: Trade) => [number, number]): number[] => {
    const out = new Array<number>(n).fill(0);
    for (const t of period.trades) {
      const [who, gain] = of(t);
      out[who] += gain;
    }
    return out;
  };
  const bought = profit(buyers.length, (t) => [t.buyer, t.value - t.price]);
  const sold = profit(sellers.length, (t) => [t.seller, t.price - t.cost]);
  const gaps = [...buyers.map((a, i) => a - bought[i]), ...sellers.map((a, i) => a - sold[i])];
  return Math.sqrt(sum(gaps.map((g) => g * g)) / gaps.length);
}

/** RMS deviation of the n-th trade's price across periods; sequence numbers seen in fewer than 2 periods are dropped. */
export function rmsdBySequence(periods: Period[], equilibrium: number): { seq: number; rmsd: number }[] {
  const out: { seq: number; rmsd: number }[] = [];
  for (let seq = 1; ; seq++) {
    const prices = periods.filter((p) => p.trades.length >= seq).map((p) => p.trades[seq - 1].price);
    if (prices.length === 0) return out;
    if (prices.length >= 2) out.push({ seq, rmsd: Math.sqrt(sum(prices.map((p) => (p - equilibrium) ** 2)) / prices.length) });
  }
}
