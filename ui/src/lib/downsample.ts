/**
 * Min/max decimation to at most 2 points per pixel column. All series share one x, so each
 * column keeps the min and max ticks of the first series that moves in it (first and last
 * tick if none does).
 * shortcut: a spike in a later series is lost while an earlier series moves in the same
 * column; upgrade to per-series x if that matters.
 */
export function downsample(ticks: number[], values: (number | null)[][], width: number) {
  const n = ticks.length;
  if (n <= 2 * width) return { ticks, values };
  const step = Math.ceil(n / width);
  const keep: number[] = [];
  for (let lo = 0; lo < n; lo += step) {
    const hi = Math.min(lo + step, n);
    let min = lo;
    let max = hi - 1;
    for (const ys of values) {
      let a = -1;
      let b = -1;
      for (let i = lo; i < hi; i++) {
        const y = ys[i];
        if (y === null) continue;
        if (a < 0 || y < (ys[a] as number)) a = i;
        if (b < 0 || y > (ys[b] as number)) b = i;
      }
      if (a >= 0 && ys[a] !== ys[b]) {
        min = a;
        max = b;
        break;
      }
    }
    keep.push(...(min < max ? [min, max] : min > max ? [max, min] : [min]));
  }
  return { ticks: keep.map((i) => ticks[i]), values: values.map((ys) => keep.map((i) => ys[i])) };
}
