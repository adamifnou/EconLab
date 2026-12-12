/**
 * Min/max decimation to at most 2 points per series per pixel column. All series share one x,
 * so each column keeps the union of every series' min and max ticks (null gaps skipped).
 */
export function downsample(ticks: number[], values: (number | null)[][], width: number) {
  const n = ticks.length;
  if (n <= 2 * width) return { ticks, values };
  const step = Math.ceil(n / width);
  const keep: number[] = [];
  for (let lo = 0; lo < n; lo += step) {
    const hi = Math.min(lo + step, n);
    const column = new Set<number>();
    for (const ys of values) {
      let a = -1;
      let b = -1;
      for (let i = lo; i < hi; i++) {
        const y = ys[i];
        if (y === null) continue;
        if (a < 0 || y < (ys[a] as number)) a = i;
        if (b < 0 || y > (ys[b] as number)) b = i;
      }
      if (a >= 0) column.add(a).add(b);
    }
    if (column.size === 0) column.add(lo);
    keep.push(...[...column].sort((p, q) => p - q));
  }
  return { ticks: keep.map((i) => ticks[i]), values: values.map((ys) => keep.map((i) => ys[i])) };
}
