export type Summary = {
  tick: number;
  living: Record<string, number>;
  properties: Record<string, Record<string, { mean: number; sum: number }>>;
  stocks: Record<string, number>;
};

export type Series = { label: string; values: (number | null)[] };

/** Chart series in three groups; a tick that lacks a series' key gets null. */
export function toSeries(summaries: Summary[], stat: "sum" | "mean") {
  const make = (label: string): Series => ({
    label,
    values: new Array(summaries.length).fill(null),
  });
  // Keyed by kind and (type, property), never by the label, so labels cannot clash.
  const living = new Map<string, Series>();
  const stocks = new Map<string, Series>();
  const properties = new Map<string, Map<string, Series>>();
  const at = (group: Map<string, Series>, key: string, label: string) => {
    let s = group.get(key);
    if (!s) group.set(key, (s = make(label)));
    return s;
  };

  // for...in, not Object.entries: this runs over every summary on each update and must not allocate per tick.
  summaries.forEach((day, i) => {
    for (const type in day.living)
      at(living, type, `living ${type}`).values[i] = day.living[type];
    for (const resource in day.stocks)
      at(stocks, resource, `stock ${resource}`).values[i] =
        day.stocks[resource];
    for (const type in day.properties) {
      let byProp = properties.get(type);
      if (!byProp) properties.set(type, (byProp = new Map()));
      const props = day.properties[type];
      for (const prop in props)
        at(byProp, prop, `${type} ${prop} (${stat})`).values[i] =
          props[prop][stat];
    }
  });

  return {
    ticks: summaries.map((s) => s.tick),
    living: [...living.values()],
    stocks: [...stocks.values()],
    properties: [...properties.values()].flatMap((byProp) => [
      ...byProp.values(),
    ]),
  };
}

/** Min and max over the shown series' non-null values; undefined when nothing is shown. */
export function yRange(
  series: Series[],
  hidden: ReadonlySet<string>,
): [number, number] | undefined {
  let lo = Infinity;
  let hi = -Infinity;
  for (const s of series) {
    if (hidden.has(s.label)) continue;
    for (const v of s.values)
      if (v !== null) {
        if (v < lo) lo = v;
        if (v > hi) hi = v;
      }
  }
  return lo <= hi ? [lo, hi] : undefined;
}
