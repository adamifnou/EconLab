export type Summary = {
  tick: number;
  living: Record<string, number>;
  properties: Record<string, Record<string, { mean: number; sum: number }>>;
  stocks: Record<string, number>;
};

export type Series = { label: string; values: (number | null)[] };

/** One series per living type, stock and type property; a tick without the key gets null. */
export function toSeries(summaries: Summary[], stat: "sum" | "mean") {
  const byLabel = new Map<string, (number | null)[]>();
  summaries.forEach((s, i) => {
    const put = (label: string, v: number) => {
      let values = byLabel.get(label);
      if (!values) byLabel.set(label, (values = new Array(summaries.length).fill(null)));
      values[i] = v;
    };
    for (const [t, n] of Object.entries(s.living)) put(`living ${t}`, n);
    for (const [r, n] of Object.entries(s.stocks)) put(`stock ${r}`, n);
    for (const [t, props] of Object.entries(s.properties))
      for (const [p, v] of Object.entries(props)) put(`${t} ${p} (${stat})`, v[stat]);
  });
  const series: Series[] = [...byLabel].map(([label, values]) => ({ label, values }));
  return { ticks: summaries.map((s) => s.tick), series };
}
